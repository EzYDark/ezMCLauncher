use anyhow::{Context, Result};
use axum::{
    Router,
    extract::{Query, State},
    response::Html,
    routing::get,
};
use serde::Deserialize;
use std::{net::SocketAddr, sync::Arc};
use tokio::sync::{Mutex, oneshot};

#[derive(Debug, Clone)]
pub struct OAuthCallback {
    pub code: String,
    pub state: String,
}

#[derive(Debug, Deserialize)]
struct CallbackQuery {
    code: Option<String>,
    state: Option<String>,
    error: Option<String>,
    error_description: Option<String>,
}

#[derive(Clone)]
struct AppState {
    sender: Arc<Mutex<Option<oneshot::Sender<Result<OAuthCallback>>>>>,
}

pub async fn wait_for_oauth_callback() -> Result<OAuthCallback> {
    let addr = SocketAddr::from(([127, 0, 0, 1], 23234));

    let (callback_sender, callback_receiver) = oneshot::channel::<Result<OAuthCallback>>();
    let (shutdown_sender, shutdown_receiver) = oneshot::channel::<()>();

    let state = AppState {
        sender: Arc::new(Mutex::new(Some(callback_sender))),
    };

    let app = Router::new()
        .route("/callback", get(handle_callback))
        .with_state(state);

    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .context("Failed to bind local OAuth callback server")?;

    let server = axum::serve(listener, app).with_graceful_shutdown(async {
        let _ = shutdown_receiver.await;
    });

    let server_task = tokio::spawn(async move {
        server.await;
    });

    let callback = callback_receiver
        .await
        .context("OAuth callback server stopped before receiving callback")??;

    let _ = shutdown_sender.send(());

    server_task.await.context("OAuth callback server failed")?;

    Ok(callback)
}

async fn handle_callback(
    State(app_state): State<AppState>,
    Query(query): Query<CallbackQuery>,
) -> Html<&'static str> {
    let result = if let Some(error) = query.error {
        let description = query.error_description.unwrap_or_default();

        Err(anyhow::anyhow!(
            "OAuth error from Ely.by: {error}: {description}"
        ))
    } else {
        match (query.code, query.state) {
            (Some(code), Some(state)) => Ok(OAuthCallback { code, state }),
            _ => Err(anyhow::anyhow!(
                "OAuth callback missing required code or state"
            )),
        }
    };

    let mut sender_guard = app_state.sender.lock().await;

    if let Some(sender) = sender_guard.take() {
        let _ = sender.send(result);
    }

    Html(
        r#"
        <!doctype html>
        <html>
            <head>
                <title>Login complete</title>
            </head>
            <body>
                <h1>Login complete</h1>
                <p>You can now return to the ezMCLauncher.</p>
                <script>
                    window.close();
                </script>
            </body>
        </html>
        "#,
    )
}
