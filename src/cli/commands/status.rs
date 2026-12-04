use crate::{
    config::Settings,
    infrastructure::database::{health::check_database, pool::create_pool},
};

/// Check database connectivity and report the current migration count.
pub async fn execute() -> Result<(), Box<dyn std::error::Error>> {
    let settings = Settings::from_env()?;
    let pool = create_pool(&settings.database).await?;
    check_database(&pool).await?;

    let migrations: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM _sqlx_migrations WHERE success = 1")
            .fetch_one(&pool)
            .await
            .unwrap_or(0);

    println!("Database connection: OK");
    println!("Applied migrations: {migrations}");
    pool.close().await;
    Ok(())
}
