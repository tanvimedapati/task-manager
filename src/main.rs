use std::{env, error::Error, process::ExitCode};

const DEFAULT_DATABASE_URL: &str = "sqlite:tasks.db";
const DEFAULT_BIND_ADDR: &str = "127.0.0.1:3000";

#[tokio::main]
async fn main() -> ExitCode {
    match run().await {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::FAILURE
        }
    }
}

async fn run() -> Result<(), Box<dyn Error>> {
    let database_url = setting(env::var("DATABASE_URL"), DEFAULT_DATABASE_URL)?;
    let bind_addr = setting(env::var("BIND_ADDR"), DEFAULT_BIND_ADDR)?;

    // The database is opened and migrated before the server starts listening.
    let pool = task_manager::db::connect(&database_url).await?;
    let listener = tokio::net::TcpListener::bind(&bind_addr).await?;
    println!("listening on http://{}", listener.local_addr()?);

    axum::serve(listener, task_manager::router(pool)).await?;
    Ok(())
}

/// Uses the default only when the variable is unset, not when it is unreadable.
fn setting(value: Result<String, env::VarError>, default: &str) -> Result<String, env::VarError> {
    match value {
        Err(env::VarError::NotPresent) => Ok(default.to_owned()),
        other => other,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unset_variable_uses_the_default() {
        let value = setting(Err(env::VarError::NotPresent), "d");
        assert_eq!(value.unwrap(), "d");
    }

    #[test]
    fn set_variable_wins() {
        assert_eq!(setting(Ok("v".to_owned()), "d").unwrap(), "v");
    }

    #[test]
    fn unreadable_variable_is_an_error() {
        let value = setting(Err(env::VarError::NotUnicode("x".into())), "d");
        assert!(value.is_err());
    }
}
