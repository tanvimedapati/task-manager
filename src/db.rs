//! Database setup and queries.

use std::str::FromStr;

use chrono::Utc;
use sqlx::{
    FromRow, Sqlite,
    query::QueryAs,
    sqlite::{SqliteArguments, SqliteConnectOptions, SqlitePool, SqlitePoolOptions, SqliteRow},
};

use crate::models::{CreateTask, Task, UpdateTask};

const MAX_CONNECTIONS: u32 = 5;

/// Opens the database, creating the file if needed, and applies migrations.
///
/// Temporary and in-memory databases are rejected, because tasks must survive a restart.
pub async fn connect(url: &str) -> Result<SqlitePool, sqlx::Error> {
    let options = SqliteConnectOptions::from_str(url)?.create_if_missing(true);
    let pool = SqlitePoolOptions::new()
        .max_connections(MAX_CONNECTIONS)
        .connect_with(options)
        .await?;
    require_database_file(&pool).await?;
    sqlx::migrate!().run(&pool).await?;
    Ok(pool)
}

/// Asks SQLite which file it opened, which covers every way of writing the URL.
async fn require_database_file(pool: &SqlitePool) -> Result<(), sqlx::Error> {
    let file: String =
        sqlx::query_scalar("SELECT file FROM pragma_database_list WHERE name = 'main'")
            .fetch_one(pool)
            .await?;
    if file.is_empty() {
        return Err(sqlx::Error::Configuration(
            "DATABASE_URL must name a database file, not a temporary or in-memory database".into(),
        ));
    }
    Ok(())
}

/// Runs an `INSERT` or `UPDATE ... RETURNING` that affects at most one row.
///
/// Every such write must go through here. Outside a transaction SQLite commits when the statement
/// finishes, after the row has been produced. `fetch_one` and `fetch_optional` stop at that row and
/// discard a commit error, so the statement is read to completion instead.
async fn write_returning<T>(
    pool: &SqlitePool,
    query: QueryAs<'_, Sqlite, T, SqliteArguments>,
) -> Result<Option<T>, sqlx::Error>
where
    T: Send + Unpin + for<'r> FromRow<'r, SqliteRow>,
{
    let rows = query.fetch_all(pool).await?;
    Ok(rows.into_iter().next())
}

/// Stores an already validated task. Both timestamps come from one clock reading.
pub async fn insert_task(pool: &SqlitePool, task: &CreateTask) -> Result<Task, sqlx::Error> {
    let now = Utc::now().timestamp_micros();
    let insert = sqlx::query_as(
        "INSERT INTO tasks (title, description, completed, created_at, updated_at) \
         VALUES (?, ?, ?, ?, ?) RETURNING *",
    )
    .bind(&task.title)
    .bind(&task.description)
    .bind(task.completed)
    .bind(now)
    .bind(now);
    write_returning(pool, insert)
        .await?
        .ok_or(sqlx::Error::RowNotFound)
}

/// Returns every task, oldest first.
pub async fn list_tasks(pool: &SqlitePool) -> Result<Vec<Task>, sqlx::Error> {
    sqlx::query_as("SELECT * FROM tasks ORDER BY created_at, id")
        .fetch_all(pool)
        .await
}

pub async fn find_task(pool: &SqlitePool, id: i64) -> Result<Option<Task>, sqlx::Error> {
    sqlx::query_as("SELECT * FROM tasks WHERE id = ?")
        .bind(id)
        .fetch_optional(pool)
        .await
}

/// Applies an already validated partial update in one statement. `None` means no such task.
///
/// `updated_at` always advances, even if the clock has not. `created_at` is never set.
pub async fn update_task(
    pool: &SqlitePool,
    id: i64,
    changes: &UpdateTask,
) -> Result<Option<Task>, sqlx::Error> {
    // A null description is a real value, so a separate flag says whether to replace it.
    let update = sqlx::query_as(
        "UPDATE tasks SET \
             title = COALESCE(?, title), \
             description = CASE WHEN ? THEN ? ELSE description END, \
             completed = COALESCE(?, completed), \
             updated_at = MAX(?, updated_at + 1) \
         WHERE id = ? RETURNING *",
    )
    .bind(&changes.title)
    .bind(changes.description.is_some())
    .bind(changes.description.as_ref().and_then(Option::as_ref))
    .bind(changes.completed)
    .bind(Utc::now().timestamp_micros())
    .bind(id);
    write_returning(pool, update).await
}

/// Permanently removes a task. Returns `false` if there was no such task.
///
/// Without `RETURNING`, `execute` runs the statement to completion, so a commit error is reported.
pub async fn delete_task(pool: &SqlitePool, id: i64) -> Result<bool, sqlx::Error> {
    let result = sqlx::query("DELETE FROM tasks WHERE id = ?")
        .bind(id)
        .execute(pool)
        .await?;
    Ok(result.rows_affected() > 0)
}

#[cfg(test)]
mod tests {
    use sqlx::{Connection, SqliteConnection};

    use super::*;
    use crate::models::Timestamp;

    const INSERT: &str = "INSERT INTO tasks (title, completed, created_at, updated_at) \
                          VALUES ('a', ?, 1, 1) RETURNING *";

    async fn temp_database() -> (tempfile::TempDir, String, SqlitePool) {
        let dir = tempfile::tempdir().unwrap();
        let url = format!("sqlite:{}", dir.path().join("test.db").display());
        let pool = connect(&url).await.unwrap();
        (dir, url, pool)
    }

    #[tokio::test]
    async fn creates_the_file_and_can_be_reopened() {
        let (dir, url, pool) = temp_database().await;
        assert!(dir.path().join("test.db").exists());
        sqlx::query(INSERT)
            .bind(false)
            .execute(&pool)
            .await
            .unwrap();
        pool.close().await;

        let pool = connect(&url).await.unwrap();
        let tasks: Vec<Task> = sqlx::query_as("SELECT * FROM tasks")
            .fetch_all(&pool)
            .await
            .unwrap();
        assert_eq!(tasks.len(), 1);
        assert_eq!(tasks[0].title, "a");
        assert!(!tasks[0].completed);
        assert_eq!(tasks[0].description, None);
    }

    #[tokio::test]
    async fn deleted_ids_are_not_reused() {
        let (_dir, _url, pool) = temp_database().await;
        let first: Task = sqlx::query_as(INSERT)
            .bind(false)
            .fetch_one(&pool)
            .await
            .unwrap();
        sqlx::query("DELETE FROM tasks")
            .execute(&pool)
            .await
            .unwrap();
        let second: Task = sqlx::query_as(INSERT)
            .bind(false)
            .fetch_one(&pool)
            .await
            .unwrap();
        assert!(second.id > first.id);
    }

    #[tokio::test]
    async fn completed_must_be_a_boolean_value() {
        let (_dir, _url, pool) = temp_database().await;
        let result = sqlx::query(INSERT).bind(2).execute(&pool).await;
        assert!(result.is_err());
    }

    #[tokio::test]
    async fn temporary_and_in_memory_databases_are_rejected() {
        let dir = tempfile::tempdir().unwrap();
        let memory_mode = format!(
            "sqlite:{}?mode=memory",
            dir.path().join("test.db").display()
        );
        let urls = [
            "",
            "sqlite:",
            "sqlite://",
            ":memory:",
            "sqlite::memory:",
            "sqlite://:memory:",
            "sqlite:%3Amemory%3A",
            "sqlite:file::memory:",
            &memory_mode,
        ];
        for url in urls {
            let error = connect(url).await.err();
            let message = error.map(|error| error.to_string()).unwrap_or_default();
            assert!(message.contains("DATABASE_URL"), "{url:?}: {message:?}");
        }
    }

    /// Holds a read transaction, which blocks any commit but not the statement before it.
    async fn block_commits(url: &str) -> SqliteConnection {
        let mut reader = SqliteConnection::connect(url).await.unwrap();
        sqlx::raw_sql("BEGIN; SELECT count(*) FROM tasks")
            .execute(&mut reader)
            .await
            .unwrap();
        reader
    }

    async fn release(mut reader: SqliteConnection) {
        sqlx::raw_sql("COMMIT").execute(&mut reader).await.unwrap();
    }

    #[tokio::test]
    async fn a_failed_insert_commit_is_an_error() {
        let (_dir, url, pool) = temp_database().await;
        let task = CreateTask {
            title: "a".to_owned(),
            description: None,
            completed: false,
        };
        let reader = block_commits(&url).await;

        let result = insert_task(&pool, &task).await;

        release(reader).await;
        assert!(result.is_err(), "{result:?}");
        assert!(list_tasks(&pool).await.unwrap().is_empty());
        assert!(insert_task(&pool, &task).await.is_ok());
    }

    #[tokio::test]
    async fn a_failed_update_commit_is_an_error() {
        let (_dir, url, pool) = temp_database().await;
        sqlx::query(INSERT)
            .bind(false)
            .execute(&pool)
            .await
            .unwrap();
        let update = || {
            sqlx::query_as::<_, Task>("UPDATE tasks SET title = ? WHERE id = ? RETURNING *")
                .bind("changed")
                .bind(1_i64)
        };
        let reader = block_commits(&url).await;

        let result = write_returning(&pool, update()).await;

        release(reader).await;
        assert!(result.is_err(), "{result:?}");
        assert_eq!(find_task(&pool, 1).await.unwrap().unwrap().title, "a");

        let updated = write_returning(&pool, update()).await.unwrap().unwrap();
        assert_eq!(updated.title, "changed");
        assert_eq!(find_task(&pool, 1).await.unwrap().unwrap().title, "changed");
    }

    #[tokio::test]
    async fn update_advances_updated_at_when_the_clock_is_behind() {
        let (_dir, _url, pool) = temp_database().await;
        // A task whose stored times are far in the future, as after the clock steps back.
        let future: i64 = 4_000_000_000_000_000;
        sqlx::query("INSERT INTO tasks (title, created_at, updated_at) VALUES ('a', ?, ?)")
            .bind(future)
            .bind(future)
            .execute(&pool)
            .await
            .unwrap();
        let changes = UpdateTask {
            title: None,
            description: None,
            completed: Some(true),
        };

        let task = update_task(&pool, 1, &changes).await.unwrap().unwrap();

        assert_eq!(task.created_at, Timestamp::try_from(future).unwrap());
        assert_eq!(task.updated_at, Timestamp::try_from(future + 1).unwrap());
        assert!(update_task(&pool, 2, &changes).await.unwrap().is_none());
    }

    #[tokio::test]
    async fn unopenable_path_is_an_error() {
        let dir = tempfile::tempdir().unwrap();
        let url = format!("sqlite:{}", dir.path().join("missing/test.db").display());
        assert!(connect(&url).await.is_err());
    }
}
