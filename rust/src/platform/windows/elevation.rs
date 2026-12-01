//! Privilégio de administrador (§5.3): a aba "Esta máquina" só altera a
//! configuração com elevação, e o serviço confere se o cliente do pipe é
//! administrador antes de aceitar uma alteração.

use std::path::Path;

use windows::core::PCWSTR;
use windows::Win32::Foundation::{CloseHandle, ERROR_CANCELLED, HANDLE};
use windows::Win32::Security::{
    CheckTokenMembership, CreateWellKnownSid, GetTokenInformation, TokenElevation, WinBuiltinAdministratorsSid, PSID, SECURITY_MAX_SID_SIZE, TOKEN_ELEVATION, TOKEN_QUERY,
};
use windows::Win32::System::Threading::{GetCurrentProcess, GetExitCodeProcess, OpenProcessToken, WaitForSingleObject, INFINITE};
use windows::Win32::UI::Shell::{ShellExecuteExW, SEE_MASK_NOASYNC, SEE_MASK_NOCLOSEPROCESS, SHELLEXECUTEINFOW};
use windows::Win32::UI::WindowsAndMessaging::SW_HIDE;

use crate::platform::wide;

/// Roda `exe args` como administrador (o Windows pergunta pelo UAC), sem
/// janela, e espera o fim. Devolve o código de saída; `Err` se a pessoa
/// recusou o UAC ou o Windows não abriu. Bloqueia: fora da thread da tela.
pub fn run_elevated(exe: &Path, args: &str) -> Result<u32, String> {
    let verb = wide("runas");
    let file = wide(&exe.display().to_string());
    let params = wide(args);
    let mut info = SHELLEXECUTEINFOW {
        cbSize: std::mem::size_of::<SHELLEXECUTEINFOW>() as u32,
        fMask: SEE_MASK_NOCLOSEPROCESS | SEE_MASK_NOASYNC,
        lpVerb: PCWSTR(verb.as_ptr()),
        lpFile: PCWSTR(file.as_ptr()),
        lpParameters: PCWSTR(params.as_ptr()),
        nShow: SW_HIDE.0,
        ..Default::default()
    };
    if let Err(e) = unsafe { ShellExecuteExW(&mut info) } {
        return Err(if e.code() == ERROR_CANCELLED.to_hresult() { "o Windows não deu permissão de administrador".into() } else { e.message() });
    }
    if info.hProcess.is_invalid() {
        return Err("o Windows não devolveu o processo da instalação".into());
    }
    let mut code = 0u32;
    let got = unsafe {
        WaitForSingleObject(info.hProcess, INFINITE);
        let got = GetExitCodeProcess(info.hProcess, &mut code);
        let _ = CloseHandle(info.hProcess);
        got
    };
    got.map_err(|e| e.message())?;
    Ok(code)
}

/// O processo atual está rodando elevado (como administrador)?
pub fn is_elevated() -> bool {
    unsafe {
        let mut token = HANDLE::default();
        if OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token).is_err() {
            return false;
        }
        let mut elevation = TOKEN_ELEVATION::default();
        let mut size = 0u32;
        let ok = GetTokenInformation(token, TokenElevation, Some(&mut elevation as *mut _ as *mut _), std::mem::size_of::<TOKEN_ELEVATION>() as u32, &mut size).is_ok();
        let _ = CloseHandle(token);
        ok && elevation.TokenIsElevated != 0
    }
}

/// `token` pertence ao grupo de administradores? Usado pelo serviço depois de
/// `ImpersonateNamedPipeClient` pra decidir se aceita alterações daquele cliente.
pub fn token_is_admin(token: HANDLE) -> bool {
    unsafe {
        let mut sid = [0u8; SECURITY_MAX_SID_SIZE as usize];
        let mut size = sid.len() as u32;
        let psid = PSID(sid.as_mut_ptr() as *mut _);
        if CreateWellKnownSid(WinBuiltinAdministratorsSid, None, Some(psid), &mut size).is_err() {
            return false;
        }
        let mut member = windows::core::BOOL(0);
        CheckTokenMembership(Some(token), psid, &mut member).is_ok() && member.as_bool()
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn elevation_query_does_not_crash() {
        // O valor depende de como os testes foram iniciados; só não pode travar.
        let _ = super::is_elevated();
    }
}
