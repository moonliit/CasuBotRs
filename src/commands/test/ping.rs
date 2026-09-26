use core::fmt;

use poise::serenity_prelude as serenity;
use serenity::model::id::MessageId;

use crate::{Context, Error};

/// ola k ase
#[poise::command(prefix_command, required_permissions = "ADMINISTRATOR")]
pub async fn ping(ctx: Context<'_>) -> Result<(), Error> {
    let (channel_id, referenced) = match ctx {
        poise::Context::Prefix(prefix_ctx) => {
            let msg = &prefix_ctx.msg;

            let referenced = if let Some(reference) = &msg.message_reference {
                reference.message_id
            } else {
                prefix_ctx
                    .say("Chamo, responde a un mensaje pa’ usar este comando pues 😅")
                    .await?;
                return Ok(());
            };

            (msg.channel_id, referenced.unwrap())
        }
        _ => {
            ctx.say("Este comando es solo con prefix (reply), mi loco 😅")
                .await?;
            return Ok(());
        }
    };

    channel_id
        .send_message(
            ctx,
            serenity::builder::CreateMessage::new()
                .content("Epa mi pana 😄, **Buford Bot** en la casa:\n\nMira pues chamo, la ONPE no es cualquier vaina chimba pa’ que tú llegues a inventar. Ese API no está libre pa’ to’ el mundo, eso tiene autenticación arrecha, permisos y acceso interno.\n\nLas mesas no se crean así porque sí, eso pasa por procesos legales y controles serios. Y encima, todo queda logueado, así que cualquier loquera te pillan de una.\n\nEn corto: no se puede ni de vaina, eso está blindado y auditado. No es un Excel pirateado, bájale dos pues 😂")
                .reference_message((channel_id, referenced)),
        )
        .await?;

    Ok(())
}

// coquesanchez :                    9 de enero
// manzanitowo :                     14 de enero
// bacc_bacchino_baker :             17 de enero
// strix_shot :                      18 de febrero

/// ola k NO ase
#[poise::command(prefix_command, slash_command, required_permissions = "ADMINISTRATOR")]
pub async fn pong(
    ctx: Context<'_>,
    // #[description = "fuck"] command: Option<String>,
) -> Result<(), Error> {
    // let msg = command.ok_or("Missing option")?;
    ctx.say("que mierda haces everyone oye").await?;
    // ctx.say(format!("Ping?: {}", msg)).await?;
    Ok(())
}
