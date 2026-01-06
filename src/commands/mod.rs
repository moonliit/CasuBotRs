pub mod music;
pub mod test;

use crate::{
    Data,
    Error,
};

pub fn all() -> Vec<poise::Command<Data, Error>> {
    vec![test::test(), music::music()]
}
