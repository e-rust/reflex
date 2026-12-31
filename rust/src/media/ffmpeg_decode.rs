//! H.264, HEVC e AV1 no viewer (Windows): o FFmpeg pelo Aylis
//! (`aylis_media::FfmpegDecoderFactory`), com as DLLs do Reflex. Na placa
//! quando ela serve; senão no processador, sem perder quadro.
//!
//! O decoder do Aylis vive numa thread só e o viewer é assíncrono (a tarefa
//! troca de thread): cada [`FfmpegDecoder`] tem a sua, e `decode` espera por ela.

use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::Duration;

use aylis_media::{FfmpegDecoderFactory, PacketDecoder, PacketDecoderFactory, PacketDecoderOptions, PacketVideoCodec, VideoDecode};

use crate::media::decode::{BgraFrame, VideoDecoder};
use crate::media::ffi::dll_dir;
use crate::media::{MediaError, Result};
use crate::proto::codec::Codec;

/// O codec no Aylis (o sem perda não passa pelo FFmpeg).
fn packet_codec(codec: Codec) -> Option<PacketVideoCodec> {
    match codec {
        Codec::H264 => Some(PacketVideoCodec::H264),
        Codec::Hevc => Some(PacketVideoCodec::H265),
        Codec::Av1 => Some(PacketVideoCodec::Av1),
        Codec::Lossless => None,
    }
}

/// O que a thread responde a cada pacote (e, antes do 1º, ao abrir).
struct Answer {
    frame: std::result::Result<Option<BgraFrame>, String>,
    hw: bool,
}

pub struct FfmpegDecoder {
    codec: Codec,
    hw: bool,
    /// Solto, a thread acaba.
    packets: Sender<Vec<u8>>,
    answers: Receiver<Answer>,
}

impl FfmpegDecoder {
    /// `hardware`: tenta a placa (o Aylis cai pro processador se ela não servir).
    pub fn open(codec: Codec, hardware: bool) -> Result<Self> {
        let packet_codec = packet_codec(codec).ok_or_else(|| MediaError::Msg(format!("{} não decodifica pelo FFmpeg", codec.label())))?;
        let dir = dll_dir().ok_or("faltam as DLLs do FFmpeg")?;
        let factory = FfmpegDecoderFactory { library_path: dir.to_string_lossy().into_owned() };
        let options = PacketDecoderOptions {
            codec: packet_codec,
            decode: if hardware { VideoDecode::Gpu } else { VideoDecode::Cpu },
            low_latency: true,
            ..Default::default()
        };
        let (packets, jobs) = channel();
        let (answer, answers) = channel();
        std::thread::Builder::new()
            .name("reflex-decode".into())
            .spawn(move || run(&factory, &options, &jobs, &answer))
            .map_err(|e| MediaError::Msg(format!("thread de decodificação: {e}")))?;
        let mut me = Self { codec, hw: false, packets, answers };
        me.wait()?;
        if hardware && !me.hw {
            log::warn!("decode de {} pela placa indisponível; usando o processador", codec.label());
        }
        Ok(me)
    }

    /// A resposta da thread ao último pedido.
    fn wait(&mut self) -> Result<Option<BgraFrame>> {
        let answer = self.answers.recv().map_err(|_| stopped())?;
        self.hw = answer.hw;
        Ok(answer.frame?)
    }
}

fn stopped() -> MediaError {
    "a thread de decodificação parou".into()
}

/// A thread: abre o decoder e responde a cada pacote até o viewer soltar.
fn run(factory: &dyn PacketDecoderFactory, options: &PacketDecoderOptions, jobs: &Receiver<Vec<u8>>, answers: &Sender<Answer>) {
    let mut decoder = match factory.open(options) {
        Ok(d) => d,
        Err(e) => {
            let _ = answers.send(Answer { frame: Err(e), hw: false });
            return;
        }
    };
    if answers.send(Answer { frame: Ok(None), hw: decoder.is_hardware() }).is_err() {
        return;
    }
    for (n, packet) in jobs.iter().enumerate() {
        let frame = newest(decoder.as_mut(), &packet, n);
        if answers.send(Answer { frame, hw: decoder.is_hardware() }).is_err() {
            return;
        }
    }
}

/// Entrega o pacote `n` e fica com o quadro mais novo que saiu.
fn newest(decoder: &mut dyn PacketDecoder, packet: &[u8], n: usize) -> std::result::Result<Option<BgraFrame>, String> {
    // O tempo só ordena: o de captura vem na mensagem do quadro.
    decoder.push(packet, n as f64)?;
    let mut newest = None;
    while let Some(frame) = decoder.next_frame(Duration::ZERO)? {
        newest = Some(frame);
    }
    newest.map(|f| BgraFrame::from_image(f.image).ok_or_else(|| "o quadro não veio em pixels".to_string())).transpose()
}

impl VideoDecoder for FfmpegDecoder {
    fn codec(&self) -> Codec {
        self.codec
    }

    fn is_hardware(&self) -> bool {
        self.hw
    }

    fn decode(&mut self, packet: &[u8]) -> Result<Option<BgraFrame>> {
        self.packets.send(packet.to_vec()).map_err(|_| stopped())?;
        self.wait()
    }
}

#[cfg(test)]
mod tests {
    use aylis_media::Frame;

    use super::*;

    /// Um decoder de mentira: o pacote `[n, erro]` faz sair `n` quadros de
    /// 1 pixel (o último com o valor `n`) ou falhar.
    #[derive(Default)]
    struct Fake(Vec<u8>);

    impl PacketDecoder for Fake {
        fn push(&mut self, packet: &[u8], _: f64) -> std::result::Result<(), String> {
            if packet[1] != 0 {
                return Err("quebrado".into());
            }
            self.0 = (1..=packet[0]).rev().collect();
            Ok(())
        }

        fn next_frame(&mut self, _: Duration) -> std::result::Result<Option<Frame>, String> {
            Ok(self.0.pop().map(|v| Frame::bgra(1, 1, vec![v; 4], 0.0)))
        }

        fn finish(&mut self) -> std::result::Result<(), String> {
            Ok(())
        }

        fn is_hardware(&self) -> bool {
            true
        }
    }

    struct FakeFactory;

    impl PacketDecoderFactory for FakeFactory {
        fn name(&self) -> &str {
            "de mentira"
        }

        fn open(&self, options: &PacketDecoderOptions) -> std::result::Result<Box<dyn PacketDecoder>, String> {
            if options.codec == PacketVideoCodec::Other { Err("sem decoder".into()) } else { Ok(Box::<Fake>::default()) }
        }
    }

    fn fake(codec: PacketVideoCodec) -> FfmpegDecoder {
        let (packets, jobs) = channel();
        let (answer, answers) = channel();
        std::thread::spawn(move || run(&FakeFactory, &PacketDecoderOptions { codec, ..Default::default() }, &jobs, &answer));
        FfmpegDecoder { codec: Codec::H264, hw: false, packets, answers }
    }

    #[test]
    fn each_packet_gives_its_newest_frame() {
        let mut d = fake(PacketVideoCodec::H264);
        assert!(d.wait().unwrap().is_none());
        assert!(d.is_hardware());
        assert!(d.decode(&[0, 0]).unwrap().is_none(), "nenhum quadro ainda");
        assert_eq!(d.decode(&[1, 0]).unwrap().unwrap().data(), [1; 4]);
        assert_eq!(d.decode(&[3, 0]).unwrap().unwrap().data(), [3; 4], "o mais novo");
    }

    #[test]
    fn a_broken_packet_does_not_end_the_decoder() {
        let mut d = fake(PacketVideoCodec::H264);
        d.wait().unwrap();
        assert_eq!(d.decode(&[1, 1]).unwrap_err().to_string(), "quebrado");
        assert_eq!(d.decode(&[2, 0]).unwrap().unwrap().data(), [2; 4]);
    }

    #[test]
    fn a_decoder_that_does_not_open_says_why() {
        let mut d = fake(PacketVideoCodec::Other);
        assert_eq!(d.wait().unwrap_err().to_string(), "sem decoder");
        assert!(d.wait().is_err(), "a thread acabou");
    }

    #[test]
    fn lossless_is_not_for_ffmpeg() {
        assert!(FfmpegDecoder::open(Codec::Lossless, true).is_err());
    }
}
