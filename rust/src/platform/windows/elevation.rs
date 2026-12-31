//! Privilégio de administrador (§5.3): o serviço confere se o cliente do pipe
//! é administrador antes de aceitar uma alteração. (Quem pede a elevação é a
//! aba "Esta máquina", pelo `run_elevated_wait` do Aylis.)

use windows::Win32::Foundation::HANDLE;
use windows::Win32::Security::{CheckTokenMembership, CreateWellKnownSid, WinBuiltinAdministratorsSid, PSID, SECURITY_MAX_SID_SIZE};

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
