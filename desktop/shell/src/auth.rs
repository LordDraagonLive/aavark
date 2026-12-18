use crate::{Result, binary, ensure, fresh, windows};
use base64::{Engine, engine::general_purpose::STANDARD};
use sha2::{Digest, Sha256};
use std::{io::ErrorKind, path::Path};
use subtle::ConstantTimeEq;
use winreg::{RegKey, enums::*};
use zeroize::Zeroizing;

const OWNER: &str = "AARVAK.Bastion.Owner";
const PROFILE: &str = r"Software\AARVAK\Bastion";
const PURPOSE: &[u8] = b"AARVAK/local-owner/1";
const SESSION: &str = "Session.v1";
const NAME: &str = "LegacyName.v1";
type Secret = Zeroizing<Vec<u8>>;
fn hash(bytes: &[u8]) -> [u8; 32] {
    Sha256::digest(bytes).into()
}
fn read(key: &RegKey, name: &str) -> Result<Option<Vec<u8>>> {
    match key.get_raw_value(name) {
        Ok(v) if v.vtype == REG_BINARY && !v.bytes.is_empty() && v.bytes.len() <= 262144 => {
            Ok(Some(v.bytes))
        }
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(None),
        _ => Err("invalid record".into()),
    }
}
#[cfg(not(test))]
fn profile() -> Result<RegKey> {
    Ok(RegKey::predef(HKEY_CURRENT_USER).create_subkey(PROFILE)?.0)
}
fn unpack(record: &[u8]) -> Result<Secret> {
    let sid = windows::identity()?;
    let data = windows::protect(record, PURPOSE, false)?;
    ensure(
        data.len() == 97 + sid.len() && matches!(data[0], 1 | 2) && data[1..1 + sid.len()] == sid,
    )?;
    Ok(data)
}
fn derive(password: &str, salt: &[u8]) -> Zeroizing<[u8; 32]> {
    let mut key = Zeroizing::new([0; 32]);
    pbkdf2::pbkdf2_hmac::<Sha256>(password.as_bytes(), salt, 600000, &mut *key);
    key
}
fn encode(name: &str, password: &str, version: u8) -> Result<Secret> {
    ensure(!name.trim().is_empty() && !password.trim().is_empty())?;
    let salt = fresh::<32>()?;
    let mut bytes = Zeroizing::new(vec![version]);
    bytes.extend(windows::identity()?);
    let spelling = if version == 1 {
        name.to_string()
    } else {
        name.to_uppercase()
    };
    bytes.extend(hash(spelling.as_bytes()));
    bytes.extend(salt);
    bytes.extend_from_slice(&*derive(password, &salt));
    windows::protect(&bytes, PURPOSE, true)
}

#[cfg(not(test))]
pub fn enrol(name: &str, password: &str) -> Result<()> {
    ensure(load()?.is_none() && !windows::admin())?;
    let sealed = encode(name, password, 2)?;
    let digest = hex::encode(hash(&sealed));
    let field = format!("Pending.{digest}");
    let user = profile()?;
    binary(&user, &field, &sealed)?;
    let result = windows::elevate(&digest);
    user.delete_value(&field)?;
    result?;
    ensure(load()?.is_some_and(|o| o.id == hash(&sealed)))
}

// This is the entire elevated entry point. Only the requesting account can
// supply and decrypt the pending record. The registry destination is fixed.
pub fn commit(digest: &str) -> Result<()> {
    ensure(
        windows::admin() && digest.len() == 64 && digest.bytes().all(|b| b.is_ascii_hexdigit()),
    )?;
    let user = RegKey::predef(HKEY_CURRENT_USER).open_subkey(PROFILE)?;
    let sealed = read(&user, &format!("Pending.{digest}"))?.ok_or("missing")?;
    ensure(hex::encode(hash(&sealed)) == digest && unpack(&sealed)?[0] == 2)?;
    let parent = RegKey::predef(HKEY_LOCAL_MACHINE)
        .open_subkey_with_flags("SOFTWARE", KEY_READ | KEY_WRITE | KEY_WOW64_64KEY)?;
    windows::publish(&parent, OWNER, &sealed)
}

pub struct Account {
    pub id: [u8; 32],
    pub profile: RegKey,
    record: Vec<u8>,
}
#[cfg(not(test))]
pub fn load() -> Result<Option<Account>> {
    let key = match RegKey::predef(HKEY_LOCAL_MACHINE)
        .open_subkey_with_flags(format!(r"SOFTWARE\{OWNER}"), KEY_READ | KEY_WOW64_64KEY)
    {
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(None),
        other => other?,
    };
    windows::verify(&key)?;
    let record = read(&key, "Record")?.ok_or("missing")?;
    unpack(&record)?;
    Ok(Some(Account {
        id: hash(&record),
        record,
        profile: profile()?,
    }))
}
impl Account {
    fn entropy(&self, field: &str) -> String {
        format!("AARVAK/Bastion/{field}/{}", STANDARD.encode(self.id))
    }
    fn get(&self, field: &str) -> Result<Option<Secret>> {
        read(&self.profile, field)?
            .map(|v| windows::protect(&v, self.entropy(field).as_bytes(), false))
            .transpose()
    }
    fn put(&self, field: &str, value: &[u8]) -> Result<()> {
        let sealed = windows::protect(value, self.entropy(field).as_bytes(), true)?;
        binary(&self.profile, field, &sealed)
    }
    pub fn session(&self) -> Option<[u8; 32]> {
        self.get(SESSION)
            .ok()
            .flatten()
            .filter(|v| v.len() == 32)
            .map(|v| hash(&v))
    }
    pub fn sign_in(&self, name: &str, password: &str) -> Result<()> {
        ensure(!name.trim().is_empty() && !password.trim().is_empty())?;
        let data = unpack(&self.record)?;
        let fields = &data[data.len() - 96..];
        let spelling = if data[0] == 2 {
            name.to_uppercase()
        } else {
            self.get(NAME)
                .ok()
                .flatten()
                .and_then(|v| String::from_utf8(v.to_vec()).ok())
                .filter(|s| {
                    s.to_uppercase() == name.to_uppercase() && hash(s.as_bytes()) == fields[..32]
                })
                .unwrap_or_else(|| name.to_owned())
        };
        let candidate = derive(password, &fields[32..64]);
        ensure(bool::from(
            candidate[..].ct_eq(&fields[64..]) & hash(spelling.as_bytes())[..].ct_eq(&fields[..32]),
        ))?;
        if data[0] == 1 {
            self.put(NAME, spelling.as_bytes())?;
        }
        self.put(SESSION, &*Zeroizing::new(fresh::<32>()?))
    }
    pub fn logout(&self) -> Result<()> {
        match self.profile.delete_value(SESSION) {
            Err(e) if e.kind() != ErrorKind::NotFound => Err(e.into()),
            _ => ensure(self.session().is_none()),
        }
    }
    pub fn handshake(&self, root: &Path, token: [u8; 32]) -> Result<Zeroizing<String>> {
        ensure(self.session() == Some(token))?;
        let id = hex::encode(self.id);
        let field = format!("Chat.v1.{id}");
        let keys = match self.get(&field)? {
            Some(keys) => keys,
            None => {
                // Never replace a missing key over existing storage.
                ensure(!root.join(&id).try_exists()?)?;
                let fresh = Zeroizing::new(fresh::<96>()?);
                self.put(&field, &*fresh)?;
                self.get(&field)?.ok_or("key")?
            }
        };
        ensure(keys.len() == 96)?;
        let secret = Zeroizing::new(hex::encode(&*keys));
        Ok(Zeroizing::new(format!(
            r#"{{"owner":"{id}","keys":"{}"}}"#,
            secret.as_str()
        )))
    }
}

#[cfg(test)]
pub fn fixture(profile: RegKey) -> Result<Account> {
    let record = read(&profile, "Fixture")?.ok_or("missing")?;
    unpack(&record)?;
    Ok(Account {
        id: hash(&record),
        record,
        profile,
    })
}

#[cfg(test)]
pub fn synthetic(profile: &RegKey, name: &str, password: &str, version: u8) -> Result<()> {
    binary(profile, "Fixture", &encode(name, password, version)?)
}

#[cfg(test)]
#[test]
fn reject_foreign_sid_and_tampering() -> Result<()> {
    let record = encode("Fixture", "generated test input", 2)?;
    let mut plain = unpack(&record)?;
    let last = windows::identity()?.len();
    plain[last] ^= 1;
    let foreign = windows::protect(&plain, PURPOSE, true)?;
    assert!(unpack(&foreign).is_err());
    let mut corrupt = record;
    let i = corrupt.len() - 1;
    corrupt[i] ^= 1;
    assert!(unpack(&corrupt).is_err());
    Ok(())
}
