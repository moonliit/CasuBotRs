use serenity::async_trait;
use songbird::{
    Songbird,
    events::{Event, EventContext, EventHandler as VoiceEventHandler, TrackEvent},
    input::YoutubeDl,
};
use std::sync::Arc;

use crate::{BotResult, Context, HttpClient, HttpKey};

// The parent command
#[poise::command(
    prefix_command,
    slash_command,
    subcommands(
        "join",
        "leave",
        "play",
    ),
    hide_in_help // optional: hide parent itself
)]
pub async fn music(_ctx: Context<'_>) -> BotResult {
    Ok(())
}

async fn get_songbird(ctx: Context<'_>) -> Arc<Songbird> {
    songbird::get(ctx.serenity_context())
        .await
        .unwrap() // Songbird voice client placed in at initialization
        .clone()
}

struct TrackErrorNotifier;

#[async_trait]
impl VoiceEventHandler for TrackErrorNotifier {
    async fn act(&self, ctx: &EventContext<'_>) -> Option<Event> {
        if let EventContext::Track(track_list) = ctx {
            for (state, handle) in *track_list {
                println!(
                    "Track {:?} encountered an error: {:?}",
                    handle.uuid(),
                    state.playing
                );
            }
        }
        None
    }
}

/// a helper.... this might be useful...
pub async fn join_helper(ctx: Context<'_>, is_command: bool) -> BotResult {
    let (guild_id, channel_id) = {
        let guild = ctx.guild().ok_or("Couldnt extract guild from message")?;
        let channel_id = guild
            .voice_states
            .get(&ctx.author().id)
            .and_then(|voice_state| voice_state.channel_id)
            .ok_or("Couldnt obtain a voice channel id")?;
        (guild.id, channel_id)
    };

    let manager = get_songbird(ctx).await;

    if manager.get(guild_id).is_some() {
        if is_command {
            ctx.say("Already connected to voice client!").await?;
        }
        return Ok(());
    }

    let handler_lock = manager.join(guild_id, channel_id).await?;
    let mut handler = handler_lock.lock().await;
    handler.add_global_event(TrackEvent::Error.into(), TrackErrorNotifier);

    Ok(())
}

/// testttt
#[poise::command(prefix_command, slash_command, guild_only)]
pub async fn join(ctx: Context<'_>) -> BotResult {
    join_helper(ctx, true).await
}

/// yet another test
#[poise::command(prefix_command, slash_command, guild_only)]
pub async fn leave(ctx: Context<'_>) -> BotResult {
    let guild_id = ctx
        .guild_id()
        .ok_or("Couldnt extract guild id from message")?;
    let manager = get_songbird(ctx).await;
    if manager.get(guild_id).is_none() {
        return Err("Not connected to a voice channel".into());
    }
    manager.remove(guild_id).await?;
    Ok(())
}

async fn get_http_client(ctx: Context<'_>) -> HttpClient {
    let data = ctx.serenity_context().data.read().await;
    data.get::<HttpKey>().cloned().unwrap() // Guaranteed to exist in typemap
}

/// big one incoming
#[poise::command(prefix_command, slash_command, guild_only)]
pub async fn play(ctx: Context<'_>, url: String) -> BotResult {
    let guild_id = ctx
        .guild_id()
        .ok_or("Couldnt extract guild id from message")?;
    join_helper(ctx, false).await?;

    let http_client = get_http_client(ctx).await;
    let manager = get_songbird(ctx).await;

    let handler_lock = manager
        .get(guild_id)
        .ok_or("Not connected to a voice channel")?;
    let mut handler = handler_lock.lock().await;

    let src = YoutubeDl::new(http_client, url);
    handler.play(src.into());

    Ok(())
}
