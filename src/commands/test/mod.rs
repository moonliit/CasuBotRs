pub mod ping;

// The parent command
#[poise::command(
    prefix_command,
    slash_command,
    subcommands(
        "ping::ping",
        "ping::pong"
    ),
    hide_in_help // optional: hide parent itself
)]
pub async fn test(_ctx: poise::Context<'_, crate::Data, crate::Error>) -> Result<(), crate::Error> {
    Ok(())
}
