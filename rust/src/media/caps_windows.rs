//! O que esta máquina Windows codifica e decodifica.
//!
//! Encoders: abre cada candidato da placa e codifica 1 quadro de verdade
//! (o mesmo critério do `caps.rs` do NoOBS: driver instalado não basta).
//! Decoders: perfis do D3D11 Video da placa + software do libavcodec.

use std::sync::OnceLock;

use crate::media::caps::EncoderChoice;
use crate::proto::codec::{Codec, CodecCap};
use windows::core::{Interface, GUID};
use windows::Win32::Graphics::Direct3D11::{
    ID3D11VideoDevice, D3D11_BIND_RENDER_TARGET, D3D11_DECODER_PROFILE_AV1_VLD_PROFILE0, D3D11_DECODER_PROFILE_H264_VLD_NOFGT, D3D11_DECODER_PROFILE_HEVC_VLD_MAIN,
};
use windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT_NV12;

use crate::media::encode::{candidates, is_hardware, open_encoder, EncoderConfig};
use crate::media::gpu::Device;

/// Tamanho do teste: o HEVC/AV1 do AMF recusam abaixo de ~320 px (medido: 256x256 falha).
const PROBE_W: u32 = 640;
const PROBE_H: u32 = 360;

fn works(dev: &Device, codec: Codec, backend: &str) -> bool {
    let cfg = EncoderConfig { codec, backend: backend.to_string(), width: PROBE_W, height: PROBE_H, fps: 30, bitrate_kbps: 1000, vbv_frames: 1, chroma444: false };
    let Ok(tex) = dev.texture(PROBE_W, PROBE_H, DXGI_FORMAT_NV12, D3D11_BIND_RENDER_TARGET) else { return false };
    match open_encoder(dev, &cfg).and_then(|mut e| e.encode(dev, &tex, true)) {
        Ok(_) => true,
        Err(e) => {
            log::info!("encoder {backend} indisponível: {e}");
            false
        }
    }
}

/// Testa os candidatos na placa de `dev`: o 1º de hardware e o de CPU, por codec.
pub fn probe_encoders(dev: &Device) -> Vec<EncoderChoice> {
    let vendor = dev.vendor_id();
    let mut out = Vec::new();
    for codec in [Codec::H264, Codec::Hevc, Codec::Av1] {
        let mut have_hw = false;
        for backend in candidates(codec, vendor) {
            let hw = is_hardware(backend);
            if hw && have_hw {
                continue;
            }
            if works(dev, codec, backend) {
                have_hw |= hw;
                out.push(EncoderChoice { cap: CodecCap { codec, hw }, backend });
            }
        }
    }
    // Sem perda: CPU pura, sempre disponível (não passa pelo teste de NV12).
    out.push(EncoderChoice { cap: CodecCap { codec: Codec::Lossless, hw: false }, backend: crate::media::lossless_codec::BACKEND });
    out
}

/// Encoders da placa padrão (testados uma vez por processo).
pub fn encoders() -> &'static [EncoderChoice] {
    static CACHE: OnceLock<Vec<EncoderChoice>> = OnceLock::new();
    CACHE.get_or_init(|| Device::create().map(|d| probe_encoders(&d)).unwrap_or_default())
}

fn hw_decode_profiles(dev: &Device) -> Vec<GUID> {
    let Ok(video) = dev.device.cast::<ID3D11VideoDevice>() else { return Vec::new() };
    let n = unsafe { video.GetVideoDecoderProfileCount() };
    (0..n).filter_map(|i| unsafe { video.GetVideoDecoderProfile(i) }.ok()).collect()
}

/// Decoders: hardware pelos perfis da placa; software pra todos.
pub fn decoders() -> Vec<CodecCap> {
    let profiles = Device::create().map(|d| hw_decode_profiles(&d)).unwrap_or_default();
    decoders_from_profiles(&profiles)
}

pub fn decoders_from_profiles(profiles: &[GUID]) -> Vec<CodecCap> {
    let mut out = Vec::new();
    for (codec, guid) in [
        (Codec::H264, D3D11_DECODER_PROFILE_H264_VLD_NOFGT),
        (Codec::Hevc, D3D11_DECODER_PROFILE_HEVC_VLD_MAIN),
        (Codec::Av1, D3D11_DECODER_PROFILE_AV1_VLD_PROFILE0),
    ] {
        if profiles.contains(&guid) {
            out.push(CodecCap { codec, hw: true });
        }
    }
    // Software: esta build tem h264, hevc e o dav1d (AV1).
    out.extend([Codec::H264, Codec::Hevc, Codec::Av1, Codec::Lossless].map(|codec| CodecCap { codec, hw: false }));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn software_decoders_always_listed() {
        let d = decoders_from_profiles(&[]);
        assert!(!d.iter().any(|c| c.hw));
        for codec in [Codec::H264, Codec::Hevc, Codec::Av1, Codec::Lossless] {
            assert!(d.contains(&CodecCap { codec, hw: false }), "{codec:?}");
        }
    }

    #[test]
    fn hardware_av1_needs_the_card_profile() {
        let d = decoders_from_profiles(&[D3D11_DECODER_PROFILE_AV1_VLD_PROFILE0]);
        assert!(d.contains(&CodecCap { codec: Codec::Av1, hw: true }));
    }

    #[test]
    #[ignore = "precisa de GPU e das DLLs do FFmpeg"]
    fn probe_finds_some_h264_encoder() {
        let dev = Device::create().unwrap();
        let found = probe_encoders(&dev);
        println!("{found:?}");
        assert!(found.iter().any(|c| c.cap.codec == Codec::H264));
    }
}
