use std::{fmt::Debug, str::FromStr};

pub fn parse_lines<T>(input: &str) -> impl Iterator<Item = Result<T, T::Err>>
where
    T: FromStr,
    T::Err: Debug,
{
    input.lines().map(str::parse::<T>)
}
