//! Confere a senha de um usuário pelo PAM, o mesmo caminho do login do
//! sistema (`/etc/pam.d/login`): as regras da máquina valem (senha, conta
//! vencida, espera depois de errar). A `libpam.so.0` é carregada na hora, então
//! compilar não precisa do pacote de desenvolvimento.
//!
//! Sem root, o `pam_unix` só confere a senha do próprio usuário (pelo
//! `unix_chkpwd`): é o caso do desbloqueio, em que o agente roda como o dono da
//! sessão. A senha não vai para o log.

use std::ffi::{c_char, c_int, c_void, CStr, CString};

/// O serviço do PAM: o do login de console.
const SERVICE: &str = "login";

const PAM_SUCCESS: c_int = 0;
const PAM_BUF_ERR: c_int = 5;
const PAM_CONV_ERR: c_int = 19;
const PAM_PROMPT_ECHO_OFF: c_int = 1;
const PAM_PROMPT_ECHO_ON: c_int = 2;
const PAM_SILENT: c_int = 0x8000;
const PAM_DISALLOW_NULL_AUTHTOK: c_int = 0x1;

#[repr(C)]
struct PamMessage {
    msg_style: c_int,
    msg: *const c_char,
}

#[repr(C)]
struct PamResponse {
    resp: *mut c_char,
    resp_retcode: c_int,
}

type ConvFn = unsafe extern "C" fn(c_int, *mut *const PamMessage, *mut *mut PamResponse, *mut c_void) -> c_int;

#[repr(C)]
struct PamConv {
    conv: ConvFn,
    appdata_ptr: *mut c_void,
}

unsafe extern "C" {
    fn calloc(n: usize, size: usize) -> *mut c_void;
    fn strdup(s: *const c_char) -> *mut c_char;
}

/// O que a conversa responde: a senha a cada pergunta escondida, o usuário a
/// cada pergunta à vista.
struct Answers {
    user: CString,
    password: CString,
}

/// A conversa do PAM (chamada por ele): as respostas vão em memória do `calloc`,
/// que o PAM libera.
unsafe extern "C" fn conversation(n: c_int, msgs: *mut *const PamMessage, resp: *mut *mut PamResponse, data: *mut c_void) -> c_int {
    if n <= 0 || msgs.is_null() || resp.is_null() || data.is_null() {
        return PAM_CONV_ERR;
    }
    // SAFETY: `data` é o `Answers` que `check` passou e que vive até o `pam_end`.
    let answers = unsafe { &*(data as *const Answers) };
    let out = unsafe { calloc(n as usize, std::mem::size_of::<PamResponse>()) } as *mut PamResponse;
    if out.is_null() {
        return PAM_BUF_ERR;
    }
    for i in 0..n as usize {
        // SAFETY: o Linux-PAM passa um vetor de `n` ponteiros para mensagens.
        let style = unsafe { (**msgs.add(i)).msg_style };
        let text = match style {
            PAM_PROMPT_ECHO_OFF => Some(answers.password.as_ptr()),
            PAM_PROMPT_ECHO_ON => Some(answers.user.as_ptr()),
            // Avisos e erros: nada a responder.
            _ => None,
        };
        if let Some(t) = text {
            // SAFETY: `out` tem `n` respostas zeradas; o `strdup` copia para o PAM liberar.
            unsafe { (*out.add(i)).resp = strdup(t) };
        }
    }
    unsafe { *resp = out };
    PAM_SUCCESS
}

/// A recusa nos casos comuns, em português (o `pam_strerror` sai no idioma
/// da máquina). Pura.
fn motivo(status: c_int) -> Option<&'static str> {
    match status {
        7 => Some("senha incorreta"),                    // PAM_AUTH_ERR
        10 => Some("usuário desconhecido nesta máquina"), // PAM_USER_UNKNOWN
        11 => Some("tentativas demais; espere um pouco"), // PAM_MAXTRIES
        12 => Some("a senha precisa ser trocada na própria máquina"), // PAM_NEW_AUTHTOK_REQD
        13 => Some("a conta está vencida"),              // PAM_ACCT_EXPIRED
        _ => None,
    }
}

type StartFn = unsafe extern "C" fn(*const c_char, *const c_char, *const PamConv, *mut *mut c_void) -> c_int;
type HandleFn = unsafe extern "C" fn(*mut c_void, c_int) -> c_int;
type StrerrorFn = unsafe extern "C" fn(*mut c_void, c_int) -> *const c_char;

/// Confere `password` de `user`. `Err` com o motivo que o PAM dá (senha errada,
/// conta bloqueada...).
pub fn check(user: &str, password: &str) -> Result<(), String> {
    let lib = unsafe { libloading::Library::new("libpam.so.0") }.map_err(|e| format!("PAM indisponível ({e})"))?;
    // SAFETY: as assinaturas são as da libpam (security/pam_appl.h).
    let (start, authenticate, acct, end, strerror) = unsafe {
        (
            lib.get::<StartFn>(b"pam_start\0").map_err(|e| e.to_string())?,
            lib.get::<HandleFn>(b"pam_authenticate\0").map_err(|e| e.to_string())?,
            lib.get::<HandleFn>(b"pam_acct_mgmt\0").map_err(|e| e.to_string())?,
            lib.get::<HandleFn>(b"pam_end\0").map_err(|e| e.to_string())?,
            lib.get::<StrerrorFn>(b"pam_strerror\0").map_err(|e| e.to_string())?,
        )
    };
    let bad = |_| "nome ou senha com caractere nulo".to_string();
    let answers = Answers { user: CString::new(user).map_err(bad)?, password: CString::new(password).map_err(bad)? };
    let service = CString::new(SERVICE).map_err(bad)?;
    let conv = PamConv { conv: conversation, appdata_ptr: &answers as *const Answers as *mut c_void };
    let mut handle: *mut c_void = std::ptr::null_mut();
    // SAFETY: `answers` e `conv` vivem até o `pam_end` abaixo.
    let status = unsafe { start(service.as_ptr(), answers.user.as_ptr(), &conv, &mut handle) };
    if status != PAM_SUCCESS || handle.is_null() {
        return Err(format!("PAM: não abriu ({status})"));
    }
    let mut status = unsafe { authenticate(handle, PAM_SILENT | PAM_DISALLOW_NULL_AUTHTOK) };
    if status == PAM_SUCCESS {
        // A conta: vencida, bloqueada ou fora do horário também recusa.
        status = unsafe { acct(handle, PAM_SILENT) };
    }
    let reason = (status != PAM_SUCCESS).then(|| match motivo(status) {
        Some(m) => m.to_string(),
        None => {
            let text = unsafe { strerror(handle, status) };
            if text.is_null() { format!("código {status}") } else { unsafe { CStr::from_ptr(text) }.to_string_lossy().into_owned() }
        }
    });
    unsafe { end(handle, status) };
    match reason {
        None => Ok(()),
        Some(r) => Err(r),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_unknown_user_is_refused() {
        // Sem PAM na máquina também é recusa: nunca deixa passar.
        assert!(check("reflex-usuario-que-nao-existe", "qualquer").is_err());
    }

    #[test]
    fn common_refusals_are_explained_in_portuguese() {
        assert_eq!(motivo(7), Some("senha incorreta"));
        assert_eq!(motivo(13), Some("a conta está vencida"));
        assert_eq!(motivo(4), None);
    }

    #[test]
    fn a_null_byte_never_reaches_pam() {
        assert_eq!(check("ana", "a\0b").unwrap_err(), "nome ou senha com caractere nulo");
    }
}