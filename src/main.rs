use std::{env, vec};

use dotenv::dotenv;
use poise::{framework, serenity_prelude as serenity};

mod commands;
mod data;

use data::{BotResult, Context, Data, Error, HttpClient, HttpKey};
use songbird::SerenityInit;

#[tokio::main]
async fn main() {
    // Load environment variables from .env file
    dotenv().ok();

    // Specify crypto provider
    rustls::crypto::ring::default_provider()
        .install_default()
        .expect("Failed to install rustls crypto provider");

    // Login with a bot token from the environment
    let token = env::var("DISCORD_TOKEN").expect("Expected a token in the environment");

    // Set gateway intents, which decides what events the bot will be notified about
    let intents = serenity::GatewayIntents::all()
        | serenity::GatewayIntents::GUILD_VOICE_STATES
        | serenity::GatewayIntents::GUILD_MESSAGES
        | serenity::GatewayIntents::DIRECT_MESSAGES
        | serenity::GatewayIntents::MESSAGE_CONTENT;

    // Options
    let options = poise::FrameworkOptions {
        prefix_options: poise::PrefixFrameworkOptions {
            prefix: Some("c!".into()),
            ..Default::default()
        },
        commands: commands::all(),
        ..Default::default()
    };

    // Framework
    let framework = poise::Framework::builder()
        .setup(move |ctx, _ready, framework| {
            Box::pin(async move {
                poise::builtins::register_globally(ctx, &framework.options().commands).await?;
                Ok(data::Data {})
            })
        })
        .options(options)
        .build();

    // Create a new instance of the Client, logging in as a bot.
    let mut client = serenity::Client::builder(token, intents)
        .framework(framework)
        .register_songbird()
        .type_map_insert::<HttpKey>(HttpClient::new())
        .await
        .expect("Error creating client");

    // Start listening for events by starting a single shard
    if let Err(why) = client.start().await {
        println!("Client error: {why:?}");
    }
}
