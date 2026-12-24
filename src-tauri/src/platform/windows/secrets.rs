//! Windows' Credential Manager.

use windows::core::{HSTRING, PWSTR};
use windows::Win32::Security::Credentials::{
    CredDeleteW, CredFree, CredReadW, CredWriteW, CREDENTIALW, CRED_PERSIST_LOCAL_MACHINE,
    CRED_TYPE_GENERIC,
};

pub fn read_secret(name: &str) -> Option<String> {
    let mut found = std::ptr::null_mut::<CREDENTIALW>();
    // SAFETY: on success Windows gives us one credential, which we copy and then free.
    unsafe {
        CredReadW(&HSTRING::from(name), CRED_TYPE_GENERIC, None, &mut found).ok()?;
        let c = &*found;
        let bytes = std::slice::from_raw_parts(c.CredentialBlob, c.CredentialBlobSize as usize);
        let key = String::from_utf8(bytes.to_vec()).ok();
        CredFree(found.cast());
        key
    }
}

pub fn write_secret(name: &str, key: &str) -> Result<(), String> {
    let target = HSTRING::from(name);
    if key.is_empty() {
        // SAFETY: only names the credential. Failing because there was none is fine.
        let _ = unsafe { CredDeleteW(&target, CRED_TYPE_GENERIC, None) };
        return Ok(());
    }
    let mut bytes = key.as_bytes().to_vec();
    let credential = CREDENTIALW {
        Type: CRED_TYPE_GENERIC,
        TargetName: PWSTR(target.as_ptr() as *mut u16),
        CredentialBlobSize: bytes.len() as u32,
        CredentialBlob: bytes.as_mut_ptr(),
        Persist: CRED_PERSIST_LOCAL_MACHINE,
        ..Default::default()
    };
    // SAFETY: Windows copies everything before returning; `target` and `bytes` outlive the call.
    unsafe { CredWriteW(&credential, 0) }.map_err(|e| e.to_string())
}
