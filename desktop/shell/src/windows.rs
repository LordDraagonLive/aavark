//! Native Windows boundary. No shell scripts, managed runtime or user-selected targets.
use crate::{Result, ensure};
use std::{
    ffi::OsStr,
    mem::{size_of, zeroed},
    os::windows::ffi::OsStrExt,
    ptr::{null, null_mut},
};
use windows_sys::Win32::{
    Foundation::*,
    Security::{Authorization::*, Cryptography::*, *},
    System::{Registry::*, Threading::*},
    UI::{Shell::*, WindowsAndMessaging::*},
};
use winreg::RegKey;
use zeroize::Zeroizing;

fn wide(s: impl AsRef<OsStr>) -> Vec<u16> {
    s.as_ref().encode_wide().chain([0]).collect()
}
struct Handle(HANDLE);
impl Drop for Handle {
    fn drop(&mut self) {
        unsafe {
            CloseHandle(self.0);
        }
    }
}
struct Alloc(*mut std::ffi::c_void);
impl Drop for Alloc {
    fn drop(&mut self) {
        unsafe {
            LocalFree(self.0);
        }
    }
}

pub fn admin() -> bool {
    unsafe { IsUserAnAdmin() != 0 }
}
pub fn identity() -> Result<Vec<u8>> {
    unsafe {
        let mut h = null_mut();
        ensure(OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut h) != 0)?;
        let token = Handle(h);
        let mut buf = [0usize; 128];
        let mut n = 0;
        ensure(
            GetTokenInformation(
                token.0,
                TokenUser,
                buf.as_mut_ptr().cast(),
                size_of_val(&buf) as u32,
                &mut n,
            ) != 0,
        )?;
        let sid = (*(buf.as_ptr() as *const TOKEN_USER)).User.Sid;
        ensure(
            IsValidSid(sid) != 0
                && IsWellKnownSid(sid, WinLocalSystemSid) == 0
                && IsWellKnownSid(sid, WinAnonymousSid) == 0,
        )?;
        Ok(std::slice::from_raw_parts(sid.cast(), GetLengthSid(sid) as usize).to_vec())
    }
}

pub fn protect(data: &[u8], purpose: &[u8], seal: bool) -> Result<Zeroizing<Vec<u8>>> {
    let blob = |b: &[u8]| CRYPT_INTEGER_BLOB {
        cbData: b.len() as u32,
        pbData: b.as_ptr().cast_mut(),
    };
    ensure(!data.is_empty() && data.len() <= 262144)?;
    unsafe {
        let mut out = zeroed::<CRYPT_INTEGER_BLOB>();
        let ok = if seal {
            CryptProtectData(
                &blob(data),
                null(),
                &blob(purpose),
                null_mut(),
                null_mut(),
                CRYPTPROTECT_UI_FORBIDDEN,
                &mut out,
            )
        } else {
            CryptUnprotectData(
                &blob(data),
                null_mut(),
                &blob(purpose),
                null_mut(),
                null_mut(),
                CRYPTPROTECT_UI_FORBIDDEN,
                &mut out,
            )
        };
        ensure(ok != 0 && !out.pbData.is_null())?;
        let _allocation = Alloc(out.pbData.cast());
        let bytes = std::slice::from_raw_parts_mut(out.pbData, out.cbData as usize);
        let copy = Zeroizing::new(bytes.to_vec());
        zeroize::Zeroize::zeroize(bytes);
        Ok(copy)
    }
}

fn sid_text(sid: PSID) -> Result<String> {
    unsafe {
        let mut p = null_mut();
        ensure(ConvertSidToStringSidW(sid, &mut p) != 0)?;
        let _s = Alloc(p.cast());
        let mut n = 0;
        while *p.add(n) != 0 {
            n += 1;
        }
        Ok(String::from_utf16(std::slice::from_raw_parts(p, n))?)
    }
}
fn owner_sid() -> Result<String> {
    let sid = identity()?;
    sid_text(sid.as_ptr().cast_mut().cast())
}

pub fn verify(key: &RegKey) -> Result<()> {
    unsafe {
        let mut owner = null_mut();
        let mut acl = null_mut();
        let mut sd = null_mut();
        ensure(
            GetSecurityInfo(
                key.raw_handle() as _,
                SE_REGISTRY_KEY,
                OWNER_SECURITY_INFORMATION | DACL_SECURITY_INFORMATION,
                &mut owner,
                null_mut(),
                &mut acl,
                null_mut(),
                &mut sd,
            ) == 0,
        )?;
        let _sd = Alloc(sd);
        let mut control = 0;
        let mut revision = 0;
        ensure(
            !owner.is_null()
                && !acl.is_null()
                && GetSecurityDescriptorControl(sd, &mut control, &mut revision) != 0
                && control & SE_DACL_PROTECTED != 0
                && sid_text(owner)? == "S-1-5-32-544",
        )?;
        let current = owner_sid()?;
        let mut reader = false;
        for i in 0..(*acl).AceCount {
            let mut ptr = null_mut();
            ensure(GetAce(acl, i.into(), &mut ptr) != 0)?;
            let ace = ptr as *const ACCESS_ALLOWED_ACE;
            ensure((*ace).Header.AceType == 0)?;
            let id = sid_text(std::ptr::addr_of!((*ace).SidStart).cast_mut().cast())?;
            if id == "S-1-5-18" || id == "S-1-5-32-544" {
                continue;
            }
            ensure(id == current && (*ace).Mask == KEY_READ)?;
            reader = true;
        }
        ensure(reader)
    }
}

pub fn publish(parent: &RegKey, name: &str, record: &[u8]) -> Result<()> {
    let pending = format!("{name}.pending.{}", hex::encode(crate::fresh::<16>()?));
    let sddl = wide(format!(
        "O:BAD:P(A;;KA;;;BA)(A;;KA;;;SY)(A;;KR;;;{})",
        owner_sid()?
    ));
    let key = unsafe {
        let mut sd = null_mut();
        ensure(
            ConvertStringSecurityDescriptorToSecurityDescriptorW(
                sddl.as_ptr(),
                1,
                &mut sd,
                null_mut(),
            ) != 0,
        )?;
        let _sd = Alloc(sd);
        let sa = SECURITY_ATTRIBUTES {
            nLength: size_of::<SECURITY_ATTRIBUTES>() as _,
            lpSecurityDescriptor: sd,
            bInheritHandle: 0,
        };
        let mut handle = null_mut();
        let mut disposition = 0;
        ensure(
            RegCreateKeyExW(
                parent.raw_handle() as _,
                wide(&pending).as_ptr(),
                0,
                null(),
                0,
                KEY_ALL_ACCESS,
                &sa,
                &mut handle,
                &mut disposition,
            ) == 0,
        )?;
        let key = RegKey::predef(handle as _);
        ensure(disposition == REG_CREATED_NEW_KEY)?;
        key
    };
    let result = (|| {
        verify(&key)?;
        crate::binary(&key, "Record", record)?;
        ensure(unsafe { RegFlushKey(key.raw_handle() as _) } == 0)?;
        drop(key);
        parent.rename_subkey(&pending, name)?;
        Ok(())
    })();
    if result.is_err() {
        let _ = parent.delete_subkey(&pending);
    }
    result
}

#[cfg(not(test))]
pub fn elevate(digest: &str) -> Result<()> {
    let exe = wide(std::env::current_exe()?);
    let args = wide(format!("--enrol {digest}"));
    let verb = wide("runas");
    unsafe {
        let mut run = zeroed::<SHELLEXECUTEINFOW>();
        run.cbSize = size_of::<SHELLEXECUTEINFOW>() as _;
        run.lpVerb = verb.as_ptr();
        run.lpFile = exe.as_ptr();
        run.lpParameters = args.as_ptr();
        run.nShow = SW_HIDE;
        run.fMask = SEE_MASK_NOCLOSEPROCESS | SEE_MASK_NOASYNC;
        ensure(ShellExecuteExW(&mut run) != 0 && !run.hProcess.is_null())?;
        let child = Handle(run.hProcess);
        ensure(WaitForSingleObject(child.0, 60000) == WAIT_OBJECT_0)?;
        let mut code = 1;
        ensure(GetExitCodeProcess(child.0, &mut code) != 0 && code == 0)
    }
}

pub fn message(text: &str) {
    unsafe {
        MessageBoxW(
            null_mut(),
            wide(text).as_ptr(),
            wide("AARVAK").as_ptr(),
            MB_ICONERROR,
        );
    }
}
