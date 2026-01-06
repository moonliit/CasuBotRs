use core::fmt;

use poise::serenity_prelude as serenity;

use crate::{
    Context,
    Error,
};

/// ola k ase
#[poise::command(prefix_command, slash_command)]
pub async fn ping(ctx: Context<'_>) -> Result<(), Error> {
    ctx.say("Pong!").await?;
    Ok(())
}

/// ola k NO ase
#[poise::command(prefix_command, slash_command)]
pub async fn pong(
    ctx: Context<'_>,
    #[description = "fuck"] command: Option<String>,
) -> Result<(), Error> {
    let msg = command.ok_or("Missing option")?;
    ctx.say(format!("Ping?: {}", msg)).await?;
    Ok(())
}
