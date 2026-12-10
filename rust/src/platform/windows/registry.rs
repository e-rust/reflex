//! Valores em HKLM: políticas e configuração de drivers (gravar exige admin;
//! ler, não).

use windows::core::{PCWSTR, PWSTR};
use windows::Win32::System::Registry::{
    RegCloseKey, RegCreateKeyExW, RegDeleteTreeW, RegEnumValueW, RegGetValueW, RegOpenKeyExW, RegSetValueExW, HKEY, HKEY_LOCAL_MACHINE, KEY_READ, KEY_SET_VALUE, REG_DWORD, REG_EXPAND_SZ,
    REG_OPTION_NON_VOLATILE, REG_SZ, REG_VALUE_TYPE, RRF_RT_REG_DWORD,
};

use crate::platform::wide;

fn set(path: &str, name: &str, kind: REG_VALUE_TYPE, data: &[u8]) -> Result<(), String> {
    let (path, name) = (wide(path), wide(name));
    unsafe {
        let mut key = HKEY::default();
        RegCreateKeyExW(HKEY_LOCAL_MACHINE, PCWSTR(path.as_ptr()), None, None, REG_OPTION_NON_VOLATILE, KEY_SET_VALUE, None, &mut key, None).ok().map_err(|e| format!("RegCreateKeyExW: {e}"))?;
        let r = RegSetValueExW(key, PCWSTR(name.as_ptr()), None, kind, Some(data));
        let _ = RegCloseKey(key);
        r.ok().map_err(|e| format!("RegSetValueExW: {e}"))
    }
}

/// `HKLM\<path>\<name>` = DWORD (cria a chave se faltar).
pub fn set_dword(path: &str, name: &str, value: u32) -> Result<(), String> {
    set(path, name, REG_DWORD, &value.to_le_bytes())
}

/// `HKLM\<path>\<name>` = texto (REG_SZ, cria a chave se faltar).
pub fn set_string(path: &str, name: &str, value: &str) -> Result<(), String> {
    let bytes: Vec<u8> = wide(value).into_iter().flat_map(u16::to_le_bytes).collect();
    set(path, name, REG_SZ, &bytes)
}

/// `HKLM\<path>\<name>` como DWORD (`None` se faltar ou for de outro tipo).
pub fn get_dword(path: &str, name: &str) -> Option<u32> {
    let (path, name) = (wide(path), wide(name));
    let mut value = 0u32;
    let mut size = 4u32;
    let r = unsafe {
        RegGetValueW(HKEY_LOCAL_MACHINE, PCWSTR(path.as_ptr()), PCWSTR(name.as_ptr()), RRF_RT_REG_DWORD, None, Some(&mut value as *mut u32 as *mut _), Some(&mut size))
    };
    r.is_ok().then_some(value)
}

/// Os textos (REG_SZ) de `HKLM\<path>`, na ordem dos nomes dos valores (a
/// lista de uma política de GPO grava `1`, `2`, …). Chave ausente: vazia.
pub fn list_strings(path: &str) -> Vec<String> {
    let path = wide(path);
    let mut key = HKEY::default();
    if unsafe { RegOpenKeyExW(HKEY_LOCAL_MACHINE, PCWSTR(path.as_ptr()), None, KEY_READ, &mut key) }.is_err() {
        return Vec::new();
    }
    let mut out: Vec<(String, String)> = Vec::new();
    for index in 0.. {
        let mut name = [0u16; 256];
        let mut name_len = name.len() as u32;
        let mut data = vec![0u8; 2048];
        let mut data_len = data.len() as u32;
        let mut kind = 0u32;
        let r = unsafe {
            RegEnumValueW(key, index, Some(PWSTR(name.as_mut_ptr())), &mut name_len, None, Some(&mut kind), Some(data.as_mut_ptr()), Some(&mut data_len))
        };
        if r.is_err() {
            break;
        }
        if kind != REG_SZ.0 && kind != REG_EXPAND_SZ.0 {
            continue;
        }
        let units: Vec<u16> = data[..data_len as usize].chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect();
        let text = crate::platform::from_wide(&units).trim().to_string();
        if !text.is_empty() {
            out.push((crate::platform::from_wide(&name[..name_len as usize]), text));
        }
    }
    unsafe {
        let _ = RegCloseKey(key);
    }
    // `1`, `2`, …, `10` pela ordem dos números; outros nomes depois.
    out.sort_by_key(|(n, _)| (n.parse::<u32>().unwrap_or(u32::MAX), n.clone()));
    out.into_iter().map(|(_, v)| v).collect()
}

/// Apaga `HKLM\<path>` com tudo dentro (ausente = ok).
pub fn delete_tree(path: &str) {
    let path = wide(path);
    unsafe {
        let _ = RegDeleteTreeW(HKEY_LOCAL_MACHINE, PCWSTR(path.as_ptr()));
    }
}
