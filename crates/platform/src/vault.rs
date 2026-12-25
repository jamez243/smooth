//! Keys, kept where Windows keeps passwords.
use windows::core::*;
use windows::Win32::Security::Credentials::*;

fn target(id: &str) -> HSTRING {
    HSTRING::from(format!("Smooth/ai/{id}"))
}

/// An empty key is the same as none.
pub fn put(id: &str, key: &str) -> Result<()> {
    if key.is_empty() {
        forget(id);
        return Ok(());
    }
    let (mut name, mut user) = (target(id).to_vec(), "Smooth\0".encode_utf16().collect::<Vec<_>>());
    name.push(0);
    let mut blob = key.as_bytes().to_vec();
    let c = CREDENTIALW {
        Type: CRED_TYPE_GENERIC,
        TargetName: PWSTR(name.as_mut_ptr()),
        CredentialBlobSize: blob.len() as u32,
        CredentialBlob: blob.as_mut_ptr(),
        Persist: CRED_PERSIST_LOCAL_MACHINE,
        UserName: PWSTR(user.as_mut_ptr()),
        ..Default::default()
    };
    unsafe { CredWriteW(&c, 0) }
}
pub fn get(id: &str) -> Option<String> {
    unsafe {
        let mut p = std::ptr::null_mut();
        CredReadW(&target(id), CRED_TYPE_GENERIC, None, &mut p).ok()?;
        let c = &*p;
        let key = std::slice::from_raw_parts(c.CredentialBlob, if c.CredentialBlob.is_null() { 0 } else { c.CredentialBlobSize as usize });
        let key = String::from_utf8(key.to_vec()).ok();
        CredFree(p as _);
        key
    }
}
pub fn forget(id: &str) {
    unsafe {
        let _ = CredDeleteW(&target(id), CRED_TYPE_GENERIC, None);
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_key_comes_back_until_it_is_forgotten() {
        let id = format!("test-{}", std::process::id());
        assert_eq!(super::get(&id), None);
        super::put(&id, "sk-ü").unwrap();
        assert_eq!(super::get(&id).as_deref(), Some("sk-ü"));
        super::put(&id, "").unwrap();
        assert_eq!(super::get(&id), None);
    }
}
