mod ely_by;

use anyhow::Result;
use dioxus::prelude::*;
use std::time::Duration;

const FAVICON: Asset = asset!("/assets/favicon.ico");
const MAIN_CSS: Asset = asset!("/assets/main.css");
const HEADER_SVG: Asset = asset!("/assets/header.svg");
const TAILWIND_CSS: Asset = asset!("/assets/tailwind.css");

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tokio::spawn(async move { cli_main().await });
    dioxus::launch(app);

    Ok(())
}

async fn cli_main() -> anyhow::Result<()> {
    println!("Hello from the CLI thread!");

    dotenvy::dotenv().ok();

    let client_id = std::env::var("ELY_CLIENT_ID")?;
    let client_secret = std::env::var("ELY_CLIENT_SECRET")?;

    let redirect_uri = "http://localhost:23234/callback";

    let auth_url = ely_by::build_ely_auth_url(&client_id, &redirect_uri)?;
    open::that(&auth_url.0)?;
    let callback =
        tokio::time::timeout(Duration::from_secs(120), ely_by::wait_for_oauth_callback())
            .await
            .context("Timed out waiting for Ely.by login")??;
    if callback.state != auth_url.1 {
        anyhow::bail!("OAuth state mismatch");
    } else {
        println!(
            "ElyBy OAuth callback received:\ncode={}\nstate={}",
            callback.code, callback.state
        )
    }

    let token =
        ely_by::exchange_code_for_token(&client_id, &client_secret, redirect_uri, &callback.code)
            .await?;

    let refreshed_token =
        ely_by::refresh_ely_token(&client_id, &client_secret, &token.refresh_token.unwrap())
            .await?;

    let account_info = ely_by::get_ely_account_info(&refreshed_token.access_token).await?;

    println!("User: {}", account_info.username);
    println!("UUID: {}", ely_by::uuid_without_dashes(&account_info.uuid));

    Ok(())
}

#[component]
fn app() -> Element {
    rsx! {
        document::Link { rel: "icon", href: FAVICON }
        document::Link { rel: "stylesheet", href: MAIN_CSS } document::Link { rel: "stylesheet", href: TAILWIND_CSS }
        Hero {}

    }
}

#[component]
pub fn Hero() -> Element {
    rsx! {
        div {
            id: "hero",
            img { src: HEADER_SVG, id: "header" }
            div { id: "links",
                a { href: "https://dioxuslabs.com/learn/0.7/", "📚 Learn Dioxus" }
                a { href: "https://dioxuslabs.com/awesome", "🚀 Awesome Dioxus" }
                a { href: "https://github.com/dioxus-community/", "📡 Community Libraries" }
                a { href: "https://github.com/DioxusLabs/sdk", "⚙️ Dioxus Development Kit" }
                a { href: "https://marketplace.visualstudio.com/items?itemName=DioxusLabs.dioxus", "💫 VSCode Extension" }
                a { href: "https://discord.gg/XgGxMSkvUM", "👋 Community Discord" }
            }
        }
    }
}
