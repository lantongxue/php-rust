//! Password-hash data and memory handling, independent of the Zend ABI.
#![forbid(unsafe_code)]

pub use argon2::Error as ParameterError;
use argon2::{Algorithm, Argon2, Block, Params, Version};
use base64ct::{Base64Unpadded, Encoding};
use subtle::ConstantTimeEq;
use zeroize::Zeroizing;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Variant {
    I,
    Id,
}

impl Variant {
    fn name(self) -> &'static str {
        match self {
            Self::I => "argon2i",
            Self::Id => "argon2id",
        }
    }

    fn algorithm(self) -> Algorithm {
        match self {
            Self::I => Algorithm::Argon2i,
            Self::Id => Algorithm::Argon2id,
        }
    }
}

#[derive(Clone, Copy)]
pub struct Cost {
    pub memory: u32,
    pub time: u32,
    pub lanes: u32,
}

#[derive(Debug)]
pub enum Error {
    Parameters(argon2::Error),
    Allocation,
}

impl From<argon2::Error> for Error {
    fn from(error: argon2::Error) -> Self {
        Self::Parameters(error)
    }
}

fn derive(
    variant: Variant,
    version: Version,
    cost: Cost,
    password: &[u8],
    salt: &[u8],
    output: &mut [u8],
) -> Result<(), Error> {
    if password.len() > u32::MAX as usize {
        return Err(argon2::Error::PwdTooLong.into());
    }
    if salt.len() < 8 {
        return Err(argon2::Error::SaltTooShort.into());
    }
    if salt.len() > u32::MAX as usize {
        return Err(argon2::Error::SaltTooLong.into());
    }
    let params = Params::new(cost.memory, cost.time, cost.lanes, Some(output.len()))?;
    let count = params.block_count();
    let mut memory = Zeroizing::new(Vec::new());
    memory
        .try_reserve_exact(count)
        .map_err(|_| Error::Allocation)?;
    memory.resize(count, Block::new());
    Argon2::new(variant.algorithm(), version, params).hash_password_into_with_memory(
        password,
        salt,
        output,
        memory.as_mut_slice(),
    )?;
    Ok(())
}

pub fn encode(variant: Variant, cost: Cost, password: &[u8], salt: &[u8]) -> Result<String, Error> {
    let mut output = Zeroizing::new([0u8; 32]);
    derive(
        variant,
        Version::V0x13,
        cost,
        password,
        salt,
        output.as_mut(),
    )?;
    Ok(format!(
        "${}$v=19$m={},t={},p={}${}${}",
        variant.name(),
        cost.memory,
        cost.time,
        cost.lanes,
        Base64Unpadded::encode_string(salt),
        Base64Unpadded::encode_string(output.as_ref()),
    ))
}

fn parse_uint(field: &str, prefix: &str) -> Option<u32> {
    let value = field.strip_prefix(prefix)?;
    if value.is_empty()
        || (value.len() > 1 && value.starts_with('0'))
        || !value.bytes().all(|byte| byte.is_ascii_digit())
    {
        return None;
    }
    value.parse().ok()
}

fn verify_inner(variant: Variant, password: &[u8], encoded: &[u8]) -> Option<bool> {
    // The old Zend adapter supplied a NUL-terminated C string to libargon2.
    let encoded = encoded.split(|&b| b == 0).next()?;
    let encoded = core::str::from_utf8(encoded).ok()?;
    let mut fields = encoded.split('$');
    if fields.next()? != "" || fields.next()? != variant.name() {
        return None;
    }
    let mut params = fields.next()?;
    let version = if params.starts_with("v=") {
        let version = Version::try_from(parse_uint(params, "v=")?).ok()?;
        params = fields.next()?;
        version
    } else {
        Version::V0x10
    };
    let mut params = params.split(',');
    let cost = Cost {
        memory: parse_uint(params.next()?, "m=")?,
        time: parse_uint(params.next()?, "t=")?,
        lanes: parse_uint(params.next()?, "p=")?,
    };
    if params.next().is_some() {
        return None;
    }
    let salt = Base64Unpadded::decode_vec(fields.next()?).ok()?;
    let expected = Base64Unpadded::decode_vec(fields.next()?).ok()?;
    if fields.next().is_some() {
        return None;
    }
    let mut output = Zeroizing::new(Vec::new());
    output.try_reserve_exact(expected.len()).ok()?;
    output.resize(expected.len(), 0u8);
    derive(variant, version, cost, password, &salt, &mut output).ok()?;
    Some(bool::from(output.as_slice().ct_eq(&expected)))
}

pub fn verify(variant: Variant, password: &[u8], encoded: &[u8]) -> bool {
    verify_inner(variant, password, encoded).unwrap_or(false)
}
