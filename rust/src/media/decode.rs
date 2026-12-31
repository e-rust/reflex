//! Decodificação no viewer (§2.3). O quadro sai em BGRA pro desenho.
//!
//! Os decoders: o sem perda ([`crate::media::lossless_codec`]) em todos os
//! sistemas; no Windows, o FFmpeg pelo Aylis ([`crate::media::ffmpeg_decode`]).

use aylis::core::{Image, ImageSource};

use crate::media::Result;
use crate::proto::codec::Codec;

#[cfg(windows)]
pub use crate::media::ffmpeg_decode::FfmpegDecoder;

/// Quadro pronto pra desenhar: BGRA compacto (`width*4` por linha), já na
/// imagem que a tela mostra (sem copiar os pixels no caminho).
#[derive(Debug, Clone)]
pub struct BgraFrame {
    pub width: u32,
    pub height: u32,
    image: Image,
}

impl BgraFrame {
    pub fn new(width: u32, height: u32, data: Vec<u8>) -> Self {
        Self { width, height, image: Image::bgra(width, height, data).as_frame() }
    }

    /// `None`: a imagem não está em pixels BGRA.
    pub fn from_image(image: Image) -> Option<Self> {
        let ImageSource::Bgra { width, height, .. } = *image.source() else { return None };
        Some(Self { width, height, image })
    }

    pub fn data(&self) -> &[u8] {
        match self.image.source() {
            ImageSource::Bgra { pixels, .. } => pixels,
            _ => &[],
        }
    }

    pub fn into_image(self) -> Image {
        self.image
    }
}

pub trait VideoDecoder: Send {
    fn codec(&self) -> Codec;
    fn is_hardware(&self) -> bool;
    /// Entrega um pacote; devolve o quadro mais novo que saiu, se saiu.
    fn decode(&mut self, packet: &[u8]) -> Result<Option<BgraFrame>>;
}

/// O decoder de `codec` (pela placa se der).
pub fn open(codec: Codec) -> Result<Box<dyn VideoDecoder>> {
    match codec {
        Codec::Lossless => Ok(Box::new(crate::media::lossless_codec::LosslessDecoder::default())),
        #[cfg(windows)]
        codec => Ok(Box::new(FfmpegDecoder::open(codec, true)?)),
        #[cfg(not(windows))]
        codec => Err(format!("{} ainda não decodifica neste sistema", codec.label()).into()),
    }
}
