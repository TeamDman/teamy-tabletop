//! DPAPI is scoped to the signed-in Windows user. No interactive prompts.
use eyre::Result;
use eyre::WrapErr;
use eyre::ensure;
use std::slice;
use windows::Win32::Foundation::HLOCAL;
use windows::Win32::Security::Cryptography::CRYPT_INTEGER_BLOB;
use windows::Win32::Security::Cryptography::CRYPTPROTECT_UI_FORBIDDEN;
use windows::Win32::Security::Cryptography::CryptProtectData;
use windows::Win32::Security::Cryptography::CryptUnprotectData;
use windows::core::Owned;
use windows::core::PCWSTR;

fn blob(data: &[u8]) -> Result<CRYPT_INTEGER_BLOB> {
    Ok(CRYPT_INTEGER_BLOB {
        cbData: u32::try_from(data.len())?,
        pbData: data.as_ptr().cast_mut(),
    })
}

pub(super) fn protect(input: &[u8], binding: &str, encrypt: bool) -> Result<Vec<u8>> {
    let data = blob(input)?;
    let entropy = blob(binding.as_bytes())?;
    let mut output = CRYPT_INTEGER_BLOB::default();
    let flags = CRYPTPROTECT_UI_FORBIDDEN;
    if encrypt {
        // SAFETY: both input slices outlive these calls. DPAPI reads the input and
        // entropy blobs and initializes output on success. No callbacks are supplied.
        unsafe {
            CryptProtectData(
                &raw const data,
                PCWSTR::null(),
                Some(&raw const entropy),
                None,
                None,
                flags,
                &raw mut output,
            )
        }
    } else {
        // SAFETY: the ciphertext and entropy buffers live through this call.
        // DPAPI initializes the output blob on success.
        unsafe {
            CryptUnprotectData(
                &raw const data,
                None,
                Some(&raw const entropy),
                None,
                None,
                flags,
                &raw mut output,
            )
        }
    }
    .wrap_err("could not protect or open this Windows user profile")?;
    // SAFETY: DPAPI transfers a LocalAlloc buffer to us on success. Owned<HLOCAL>
    // uniquely releases it with LocalFree after the copy, including on error.
    let _allocation = unsafe { Owned::new(HLOCAL(output.pbData.cast())) };
    ensure!(
        !output.pbData.is_null() && output.cbData > 0,
        "empty DPAPI result"
    );
    // SAFETY: the initialized buffer contains cbData bytes and is still owned here.
    Ok(unsafe { slice::from_raw_parts(output.pbData, output.cbData as usize) }.to_vec())
}

#[cfg(test)]
mod tests {
    use super::protect;
    #[test]
    fn protection_is_bound_to_the_selected_profile() {
        let source = b"test-only";
        let saved = protect(source, "test/a", true).unwrap();
        assert_ne!(saved, source);
        assert_eq!(protect(&saved, "test/a", false).unwrap(), source);
        assert!(
            protect(&saved, "test/b", false)
                .unwrap_err()
                .to_string()
                .contains("Windows user profile")
        );
    }
}
