use std::convert::CheckedCastFromInt;
use std::fmt::{Debug, Display};
use std::str::{self, FromStr};

use crate::Error;

pub fn to_integral<I: FromStr + Display + CheckedCastFromInt<i64>>(str: &str, base: u32) -> Result<I, Error>
where
    <I as FromStr>::Err: Debug,
{
    let mut aux = 0;
    if base == 16
        && str.len() > 1
        && str.as_bytes()[0] as char == '0'
        && str.as_bytes()[1] as char == 'x'
    {
        aux += 2;
    }

    match i64::from_str_radix(&str[aux..], base) {
        Ok(r) => {
            return Ok(r.strict_cast::<I>());
        }
        Err(e) => {
            return Err(Error::send(&format!(
                "Erro parsing {str} to integral: {:#?}",
                e
            )));
        }
    }
}

pub fn to_float<F: FromStr>(str: &str) -> Result<F, Error>
where
    <F as FromStr>::Err: Debug,
{
    match str.to_string().parse::<F>() {
        Ok(r) => return Ok(r),
        Err(e) => {
            return Err(Error::send(&format!(
                "Erro parsing {str} to integral: {:#?}",
                e
            )));
        }
    }
}

pub fn parse_vector<const N: usize>(str: &str) -> Result<[u8; N], Error> {
    let invalid = || -> Result<[u8; N], Error> { return Err(Error::send("Invalid format")) };

    // std::array<std::byte, N> bytes;
    let mut bytes: [u8; N] = [0; N];
    let mut chars = str.chars();

    // TODO: remove unwrap
    if chars.next().unwrap() != '[' {
        invalid()?;
    }

    for i in 0..N - 1 {
        bytes[i] = to_integral::<u8>(&chars.as_str()[..4], 16)?;

        for _ in 0..4 {
            chars.next();
        }

        // TODO: remove unwrap
        if chars.next().unwrap() != ',' {
            invalid()?;
        }
    }

    bytes[N - 1] = to_integral::<u8>(&chars.as_str()[..4], 16)?;
    for _ in 0..4 {
        chars.next();
    }

    // TODO: remove unwrap
    if chars.next().unwrap() != ']' {
        invalid()?;
    }

    // if (c != text.end())
    if !str.ends_with(chars.next().unwrap()) {
        invalid()?;
    }

    return Ok(bytes);
}
