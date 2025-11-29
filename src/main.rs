use anyhow::{Context, Result};
use aws_credential_types::Credentials;
use aws_sdk_dynamodb::types::{AttributeDefinition, KeySchemaElement, KeyType, ProvisionedThroughput, ScalarAttributeType, AttributeValue};
use clap::{Parser, Subcommand};
use rustyline::DefaultEditor;
use serde::{Deserialize, Serialize};
use std::env;
use std::io::{self, Write};
use std::path::PathBuf;

#[derive(Debug, Deserialize, Serialize)]
struct Config {
    postgres: Option<PostgresConfig>,
    dynamodb: Option<DynamoConfig>,
}

#[derive(Debug, Deserialize, Serialize)]
struct PostgresConfig {
    host: Option<String>,
    port: Option<u16>,
    user: Option<String>,
    password: Option<String>,
}

#[derive(Debug, Deserialize, Serialize)]
struct DynamoConfig {
    endpoint_url: Option<String>,
    region: Option<String>,
    access_key: Option<String>,
    secret_key: Option<String>,
}

#[derive(Parser)]
#[command(name = "db")]
#[command(about = "Database management tool for PostgreSQL and DynamoDB")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// PostgreSQL operations
    Ps {
        #[command(subcommand)]
        cmd: PostgresCommand,
    },
    /// DynamoDB operations
    Ddb {
        #[command(subcommand)]
        cmd: DynamoCommand,
    },
    /// Check for updates and upgrade to the latest version
    Upgrade {
        /// Force upgrade even if already on latest version
        #[arg(long)]
        force: bool,
    },
}

#[derive(Subcommand)]
enum PostgresCommand {
    /// List all databases
    Ls {
        #[arg(long)]
        host: Option<String>,
        #[arg(long)]
        port: Option<u16>,
        #[arg(long)]
        user: Option<String>,
        #[arg(long)]
        password: Option<String>,
    },
    /// Create a new database
    Create {
        name: String,
        #[arg(long)]
        host: Option<String>,
        #[arg(long)]
        port: Option<u16>,
        #[arg(long)]
        user: Option<String>,
        #[arg(long)]
        password: Option<String>,
    },
    /// Configure PostgreSQL settings interactively
    Config,
    /// Database or table operations (use <dbName> or <dbName>.<tableName>)
    Target {
        /// Database name (e.g., "mydb") or table name (e.g., "mydb.users")
        target: String,
        #[command(subcommand)]
        cmd: TargetCommand,
    },
}

#[derive(Subcommand)]
enum TargetCommand {
    /// List tables (for database) or rows (for table)
    Ls {
        /// Number of rows to show (for table operations, default: 10)
        #[arg(default_value_t = 10, value_name = "LIMIT")]
        limit: usize,
        /// WHERE clause for filtering rows (for table operations, e.g., "status = 'active'")
        #[arg(long)]
        where_clause: Option<String>,
        /// ORDER BY clause for sorting rows (for table operations, e.g., "created_at DESC")
        #[arg(long)]
        order: Option<String>,
        #[arg(long)]
        host: Option<String>,
        #[arg(long)]
        port: Option<u16>,
        #[arg(long)]
        user: Option<String>,
        #[arg(long)]
        password: Option<String>,
    },
    /// Delete database or table (with confirmation)
    Delete {
        #[arg(long)]
        host: Option<String>,
        #[arg(long)]
        port: Option<u16>,
        #[arg(long)]
        user: Option<String>,
        #[arg(long)]
        password: Option<String>,
    },
    /// Describe table schema (table operations only)
    Desc {
        #[arg(long)]
        host: Option<String>,
        #[arg(long)]
        port: Option<u16>,
        #[arg(long)]
        user: Option<String>,
        #[arg(long)]
        password: Option<String>,
    },
}

#[derive(Subcommand)]
enum DynamoCommand {
    /// List all tables
    Ls {
        #[arg(long)]
        endpoint_url: Option<String>,
        #[arg(long)]
        region: Option<String>,
        #[arg(long)]
        access_key: Option<String>,
        #[arg(long)]
        secret_key: Option<String>,
    },
    /// Create a new table
    Create {
        name: String,
        #[arg(long)]
        endpoint_url: Option<String>,
        #[arg(long)]
        region: Option<String>,
        #[arg(long)]
        access_key: Option<String>,
        #[arg(long)]
        secret_key: Option<String>,
    },
    /// Configure DynamoDB settings interactively
    Config,
    /// Table-specific operations
    Table {
        table_name: String,
        #[command(subcommand)]
        cmd: TableCommand,
    },
}

#[derive(Subcommand)]
enum TableCommand {
    /// Query items by partition key (and optionally sort key)
    Query {
        pk: String,
        sk: Option<String>,
        #[arg(long)]
        endpoint_url: Option<String>,
        #[arg(long)]
        region: Option<String>,
        #[arg(long)]
        access_key: Option<String>,
        #[arg(long)]
        secret_key: Option<String>,
    },
    /// Get a single item by its primary key
    Get {
        pk: String,
        sk: String,
        #[arg(long)]
        endpoint_url: Option<String>,
        #[arg(long)]
        region: Option<String>,
        #[arg(long)]
        access_key: Option<String>,
        #[arg(long)]
        secret_key: Option<String>,
    },
    /// Scan all items in a table
    Scan {
        #[arg(long, default_value_t = 100)]
        limit: i32,
        #[arg(long)]
        endpoint_url: Option<String>,
        #[arg(long)]
        region: Option<String>,
        #[arg(long)]
        access_key: Option<String>,
        #[arg(long)]
        secret_key: Option<String>,
    },
    /// Delete a table (with confirmation)
    Delete {
        #[arg(long)]
        endpoint_url: Option<String>,
        #[arg(long)]
        region: Option<String>,
        #[arg(long)]
        access_key: Option<String>,
        #[arg(long)]
        secret_key: Option<String>,
    },
}

fn get_config_path() -> PathBuf {
    let home = env::var("HOME").expect("HOME environment variable not set");
    PathBuf::from(home).join(".db").join("config.toml")
}

fn load_config() -> Result<Config> {
    let config_path = get_config_path();
    
    if !config_path.exists() {
        return Ok(Config {
            postgres: None,
            dynamodb: None,
        });
    }

    let contents = std::fs::read_to_string(&config_path)
        .with_context(|| format!("Failed to read config file: {}", config_path.display()))?;
    
    let config: Config = toml::from_str(&contents)
        .with_context(|| format!("Failed to parse config file: {}", config_path.display()))?;
    
    Ok(config)
}

fn save_config(config: &Config) -> Result<()> {
    let config_path = get_config_path();
    
    // Create directory if it doesn't exist
    if let Some(parent) = config_path.parent() {
        std::fs::create_dir_all(parent)
            .with_context(|| format!("Failed to create config directory: {}", parent.display()))?;
    }
    
    let toml_string = toml::to_string_pretty(config)
        .context("Failed to serialize config to TOML")?;
    
    std::fs::write(&config_path, toml_string)
        .with_context(|| format!("Failed to write config file: {}", config_path.display()))?;
    
    println!("Configuration saved to {}", config_path.display());
    Ok(())
}

fn should_mask(field_name: &str) -> bool {
    let lower = field_name.to_lowercase();
    lower.contains("password") || lower.contains("key") || lower.contains("secret")
}

fn prompt_with_default(prompt: &str, field_name: &str, current_value: Option<&String>) -> Result<Option<String>> {
    if should_mask(field_name) {
        prompt_with_default_masked(prompt, current_value)
    } else {
        prompt_with_default_visible(prompt, current_value)
    }
}

fn prompt_with_default_visible(prompt: &str, current_value: Option<&String>) -> Result<Option<String>> {
    let mut rl = DefaultEditor::new().context("Failed to initialize readline")?;
    
    let prompt_text = if let Some(val) = current_value {
        format!("{} [current: {}] (press Enter to keep, or type new value): ", prompt, val)
    } else {
        format!("{} (press Enter to skip): ", prompt)
    };
    
    loop {
        match rl.readline(&prompt_text) {
            Ok(line) => {
                let trimmed = line.trim();
                if trimmed.is_empty() {
                    return Ok(current_value.cloned());
                }
                return Ok(Some(trimmed.to_string()));
            }
            Err(rustyline::error::ReadlineError::Interrupted) => {
                println!("\nConfiguration cancelled.");
                return Err(anyhow::anyhow!("Configuration cancelled by user"));
            }
            Err(e) => {
                return Err(anyhow::anyhow!("Readline error: {}", e));
            }
        }
    }
}

fn prompt_with_default_masked(prompt: &str, current_value: Option<&String>) -> Result<Option<String>> {
    // Print the prompt
    if let Some(_) = current_value {
        print!("{} [current: ***] (press Enter to keep, or type new value): ", prompt);
    } else {
        print!("{} (press Enter to skip): ", prompt);
    }
    io::stdout().flush().context("Failed to flush stdout")?;
    
    // Read password with masking
    let input = rpassword::read_password()
        .context("Failed to read password input")?;
    
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return Ok(current_value.cloned());
    }
    
    Ok(Some(trimmed.to_string()))
}

fn configure_postgres() -> Result<()> {
    let mut config = load_config().context("Failed to load config")?;
    let current = config.postgres.as_ref();
    
    println!("Configure PostgreSQL settings (leave empty to keep current value or skip)");
    println!();
    
    let host = prompt_with_default("Host", "host", current.and_then(|c| c.host.as_ref()))?;
    
    // Handle port separately to avoid temporary value issues
    let port_str_opt = if let Some(port_val) = current.and_then(|c| c.port) {
        Some(port_val.to_string())
    } else {
        None
    };
    let port_str = prompt_with_default("Port", "port", port_str_opt.as_ref())?;
    let port = port_str.and_then(|s| s.parse::<u16>().ok());
    
    let user = prompt_with_default("User", "user", current.and_then(|c| c.user.as_ref()))?;
    let password = prompt_with_default("Password", "password", current.and_then(|c| c.password.as_ref()))?;
    
    config.postgres = Some(PostgresConfig {
        host,
        port,
        user,
        password,
    });
    
    save_config(&config)?;
    Ok(())
}

fn configure_dynamodb() -> Result<()> {
    let mut config = load_config().context("Failed to load config")?;
    let current = config.dynamodb.as_ref();
    
    println!("Configure DynamoDB settings (leave empty to keep current value or skip)");
    println!();
    
    let endpoint_url = prompt_with_default("Endpoint URL", "endpoint_url", current.and_then(|c| c.endpoint_url.as_ref()))?;
    let region = prompt_with_default("Region", "region", current.and_then(|c| c.region.as_ref()))?;
    let access_key = prompt_with_default("Access Key", "access_key", current.and_then(|c| c.access_key.as_ref()))?;
    let secret_key = prompt_with_default("Secret Key", "secret_key", current.and_then(|c| c.secret_key.as_ref()))?;
    
    config.dynamodb = Some(DynamoConfig {
        endpoint_url,
        region,
        access_key,
        secret_key,
    });
    
    save_config(&config)?;
    Ok(())
}

// Parse target string into database and optional table name
fn parse_target(target: &str) -> (String, Option<String>) {
    if let Some(dot_pos) = target.find('.') {
        let db_name = target[..dot_pos].to_string();
        let table_name = target[dot_pos + 1..].to_string();
        (db_name, Some(table_name))
    } else {
        (target.to_string(), None)
    }
}

#[tokio::main]
async fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().collect();
    
    // Transform "db ps <dbName> <command>" to "db ps target <dbName> <command>"
    // if <dbName> is not a known subcommand
    let transformed_args = if args.len() >= 4 {
        if args.get(1) == Some(&"ps".to_string()) && args.get(2).is_some() {
            let second_arg = args.get(2).unwrap();
            // Check if it's a known subcommand
            let known_commands = ["ls", "create", "config", "target"];
            if !known_commands.contains(&second_arg.as_str()) {
                // It's likely a database/table name, transform to use "target" subcommand
                let mut new_args = vec![args[0].clone()];
                new_args.push("ps".to_string());
                new_args.push("target".to_string());
                new_args.extend_from_slice(&args[2..]);
                new_args
            } else {
                args
            }
        } else if args.get(1) == Some(&"ddb".to_string()) && args.get(2).is_some() {
            let second_arg = args.get(2).unwrap();
            // Check if it's a known subcommand
            let known_commands = ["ls", "create", "config", "table"];
            if !known_commands.contains(&second_arg.as_str()) {
                // It's likely a table name, transform to use "table" subcommand
                let mut new_args = vec![args[0].clone()];
                new_args.push("ddb".to_string());
                new_args.push("table".to_string());
                new_args.extend_from_slice(&args[2..]);
                new_args
            } else {
                args
            }
        } else {
            args
        }
    } else {
        args
    };
    
    let cli = Cli::try_parse_from(transformed_args)
        .context("Failed to parse command line arguments")?;
    let config = load_config().context("Failed to load config")?;

    match cli.command {
        Commands::Ps { cmd } => match cmd {
            PostgresCommand::Ls {
                host,
                port,
                user,
                password,
            } => {
                let pg_config = config.postgres.as_ref();
                let host = host
                    .or_else(|| pg_config.and_then(|c| c.host.clone()))
                    .unwrap_or_else(|| "localhost".to_string());
                let port = port
                    .or_else(|| pg_config.and_then(|c| c.port))
                    .unwrap_or(5432);
                let user = user
                    .or_else(|| pg_config.and_then(|c| c.user.clone()))
                    .unwrap_or_else(|| "postgres".to_string());
                let password = password
                    .or_else(|| pg_config.and_then(|c| c.password.clone()))
                    .or_else(|| env::var("PGPASSWORD").ok());
                list_postgres_databases(&host, port, &user, password.as_deref()).await?;
            }
            PostgresCommand::Create {
                name,
                host,
                port,
                user,
                password,
            } => {
                let pg_config = config.postgres.as_ref();
                let host = host
                    .or_else(|| pg_config.and_then(|c| c.host.clone()))
                    .unwrap_or_else(|| "localhost".to_string());
                let port = port
                    .or_else(|| pg_config.and_then(|c| c.port))
                    .unwrap_or(5432);
                let user = user
                    .or_else(|| pg_config.and_then(|c| c.user.clone()))
                    .unwrap_or_else(|| "postgres".to_string());
                let password = password
                    .or_else(|| pg_config.and_then(|c| c.password.clone()))
                    .or_else(|| env::var("PGPASSWORD").ok());
                create_postgres_database(&name, &host, port, &user, password.as_deref()).await?;
            }
            PostgresCommand::Config => {
                configure_postgres()?;
            }
            PostgresCommand::Target { target, cmd } => {
                let (db_name, table_name) = parse_target(&target);
                let pg_config = config.postgres.as_ref();
                
                let host = match &cmd {
                    TargetCommand::Ls { host, .. } => host.clone(),
                    TargetCommand::Delete { host, .. } => host.clone(),
                    TargetCommand::Desc { host, .. } => host.clone(),
                }
                    .or_else(|| pg_config.and_then(|c| c.host.clone()))
                    .unwrap_or_else(|| "localhost".to_string());
                
                let port = match &cmd {
                    TargetCommand::Ls { port, .. } => *port,
                    TargetCommand::Delete { port, .. } => *port,
                    TargetCommand::Desc { port, .. } => *port,
                }
                    .or_else(|| pg_config.and_then(|c| c.port))
                    .unwrap_or(5432);
                
                let user = match &cmd {
                    TargetCommand::Ls { user, .. } => user.clone(),
                    TargetCommand::Delete { user, .. } => user.clone(),
                    TargetCommand::Desc { user, .. } => user.clone(),
                }
                    .or_else(|| pg_config.and_then(|c| c.user.clone()))
                    .unwrap_or_else(|| "postgres".to_string());
                
                let password = match &cmd {
                    TargetCommand::Ls { password, .. } => password.clone(),
                    TargetCommand::Delete { password, .. } => password.clone(),
                    TargetCommand::Desc { password, .. } => password.clone(),
                }
                    .or_else(|| pg_config.and_then(|c| c.password.clone()))
                    .or_else(|| env::var("PGPASSWORD").ok());
                
                match (table_name, cmd) {
                    (None, TargetCommand::Ls { limit: _, .. }) => {
                        // Database: list tables
                        list_postgres_tables(&db_name, &host, port, &user, password.as_deref()).await?;
                    }
                    (None, TargetCommand::Delete { .. }) => {
                        // Database: delete with confirmation
                        delete_postgres_database(&db_name, &host, port, &user, password.as_deref()).await?;
                    }
                    (Some(table), TargetCommand::Ls { limit, where_clause, order, .. }) => {
                        // Table: list rows
                        list_postgres_table_rows(&db_name, &table, limit, where_clause.as_deref(), order.as_deref(), &host, port, &user, password.as_deref()).await?;
                    }
                    (Some(table), TargetCommand::Delete { .. }) => {
                        // Table: delete with confirmation
                        delete_postgres_table(&db_name, &table, &host, port, &user, password.as_deref()).await?;
                    }
                    (Some(table), TargetCommand::Desc { .. }) => {
                        // Table: describe schema
                        describe_postgres_table(&db_name, &table, &host, port, &user, password.as_deref()).await?;
                    }
                    (None, TargetCommand::Desc { .. }) => {
                        return Err(anyhow::anyhow!("'desc' command is only available for tables (use <dbName>.<tableName>)"));
                    }
                }
            }
        },
        Commands::Ddb { cmd } => match cmd {
            DynamoCommand::Ls {
                endpoint_url,
                region,
                access_key,
                secret_key,
            } => {
                let ddb_config = config.dynamodb.as_ref();
                let endpoint_url = endpoint_url
                    .or_else(|| ddb_config.and_then(|c| c.endpoint_url.clone()))
                    .unwrap_or_else(|| "http://localhost:8000".to_string());
                let region = region
                    .or_else(|| ddb_config.and_then(|c| c.region.clone()))
                    .unwrap_or_else(|| "us-east-1".to_string());
                let access_key = access_key
                    .or_else(|| ddb_config.and_then(|c| c.access_key.clone()));
                let secret_key = secret_key
                    .or_else(|| ddb_config.and_then(|c| c.secret_key.clone()));
                list_dynamodb_tables(&endpoint_url, &region, access_key.as_deref(), secret_key.as_deref()).await?;
            }
            DynamoCommand::Create {
                name,
                endpoint_url,
                region,
                access_key,
                secret_key,
            } => {
                let ddb_config = config.dynamodb.as_ref();
                let endpoint_url = endpoint_url
                    .or_else(|| ddb_config.and_then(|c| c.endpoint_url.clone()))
                    .unwrap_or_else(|| "http://localhost:8000".to_string());
                let region = region
                    .or_else(|| ddb_config.and_then(|c| c.region.clone()))
                    .unwrap_or_else(|| "us-east-1".to_string());
                let access_key = access_key
                    .or_else(|| ddb_config.and_then(|c| c.access_key.clone()));
                let secret_key = secret_key
                    .or_else(|| ddb_config.and_then(|c| c.secret_key.clone()));
                create_dynamodb_table(&name, &endpoint_url, &region, access_key.as_deref(), secret_key.as_deref()).await?;
            }
            DynamoCommand::Config => {
                configure_dynamodb()?;
            }
            DynamoCommand::Table { table_name, cmd } => {
                let ddb_config = config.dynamodb.as_ref();
                
                match cmd {
                    TableCommand::Query {
                        pk,
                        sk,
                        endpoint_url,
                        region,
                        access_key,
                        secret_key,
                    } => {
                        let endpoint_url = endpoint_url
                            .or_else(|| ddb_config.and_then(|c| c.endpoint_url.clone()))
                            .unwrap_or_else(|| "http://localhost:8000".to_string());
                        let region = region
                            .or_else(|| ddb_config.and_then(|c| c.region.clone()))
                            .unwrap_or_else(|| "us-east-1".to_string());
                        let access_key = access_key
                            .or_else(|| ddb_config.and_then(|c| c.access_key.clone()));
                        let secret_key = secret_key
                            .or_else(|| ddb_config.and_then(|c| c.secret_key.clone()));
                        query_dynamodb_items(&table_name, &pk, sk.as_deref(), &endpoint_url, &region, access_key.as_deref(), secret_key.as_deref()).await?;
                    }
                    TableCommand::Get {
                        pk,
                        sk,
                        endpoint_url,
                        region,
                        access_key,
                        secret_key,
                    } => {
                        let endpoint_url = endpoint_url
                            .or_else(|| ddb_config.and_then(|c| c.endpoint_url.clone()))
                            .unwrap_or_else(|| "http://localhost:8000".to_string());
                        let region = region
                            .or_else(|| ddb_config.and_then(|c| c.region.clone()))
                            .unwrap_or_else(|| "us-east-1".to_string());
                        let access_key = access_key
                            .or_else(|| ddb_config.and_then(|c| c.access_key.clone()));
                        let secret_key = secret_key
                            .or_else(|| ddb_config.and_then(|c| c.secret_key.clone()));
                        get_dynamodb_item(&table_name, &pk, &sk, &endpoint_url, &region, access_key.as_deref(), secret_key.as_deref()).await?;
                    }
                    TableCommand::Scan {
                        limit,
                        endpoint_url,
                        region,
                        access_key,
                        secret_key,
                    } => {
                        let endpoint_url = endpoint_url
                            .or_else(|| ddb_config.and_then(|c| c.endpoint_url.clone()))
                            .unwrap_or_else(|| "http://localhost:8000".to_string());
                        let region = region
                            .or_else(|| ddb_config.and_then(|c| c.region.clone()))
                            .unwrap_or_else(|| "us-east-1".to_string());
                        let access_key = access_key
                            .or_else(|| ddb_config.and_then(|c| c.access_key.clone()));
                        let secret_key = secret_key
                            .or_else(|| ddb_config.and_then(|c| c.secret_key.clone()));
                        scan_dynamodb_table(&table_name, limit, &endpoint_url, &region, access_key.as_deref(), secret_key.as_deref()).await?;
                    }
                    TableCommand::Delete {
                        endpoint_url,
                        region,
                        access_key,
                        secret_key,
                    } => {
                        let endpoint_url = endpoint_url
                            .or_else(|| ddb_config.and_then(|c| c.endpoint_url.clone()))
                            .unwrap_or_else(|| "http://localhost:8000".to_string());
                        let region = region
                            .or_else(|| ddb_config.and_then(|c| c.region.clone()))
                            .unwrap_or_else(|| "us-east-1".to_string());
                        let access_key = access_key
                            .or_else(|| ddb_config.and_then(|c| c.access_key.clone()));
                        let secret_key = secret_key
                            .or_else(|| ddb_config.and_then(|c| c.secret_key.clone()));
                        delete_dynamodb_table(&table_name, &endpoint_url, &region, access_key.as_deref(), secret_key.as_deref()).await?;
                    }
                }
            }
        },
        Commands::Upgrade { force } => {
            upgrade_binary(force).await?;
        }
    }

    Ok(())
}

async fn list_postgres_databases(
    host: &str,
    port: u16,
    user: &str,
    password: Option<&str>,
) -> Result<()> {
    let password = password.unwrap_or("");
    let connection_string = if password.is_empty() {
        format!("host={} port={} user={} dbname=postgres", host, port, user)
    } else {
        format!("host={} port={} user={} password={} dbname=postgres", host, port, user, password)
    };

    let (client, connection) = tokio_postgres::connect(&connection_string, tokio_postgres::NoTls)
        .await
        .context("Failed to connect to PostgreSQL")?;

    tokio::spawn(async move {
        if let Err(e) = connection.await {
            eprintln!("Connection error: {}", e);
        }
    });

    let rows = client
        .query(
            "SELECT datname FROM pg_database WHERE datistemplate = false ORDER BY datname",
            &[],
        )
        .await
        .context("Failed to query databases")?;

    println!("PostgreSQL databases on {}:{}:", host, port);
    let count = rows.len();
    for row in rows {
        let db_name: String = row.get(0);
        println!("  - {}", db_name);
    }
    println!("\nTotal: {} database(s)", count);

    Ok(())
}

async fn create_postgres_database(
    name: &str,
    host: &str,
    port: u16,
    user: &str,
    password: Option<&str>,
) -> Result<()> {
    let password = password.unwrap_or("");
    let connection_string = if password.is_empty() {
        format!("host={} port={} user={} dbname=postgres", host, port, user)
    } else {
        format!("host={} port={} user={} password={} dbname=postgres", host, port, user, password)
    };

    let (client, connection) = tokio_postgres::connect(&connection_string, tokio_postgres::NoTls)
        .await
        .context("Failed to connect to PostgreSQL")?;

    tokio::spawn(async move {
        if let Err(e) = connection.await {
            eprintln!("Connection error: {}", e);
        }
    });

    // Escape the database name to prevent SQL injection
    let escaped_name = name.replace('"', "\"\"");
    let query = format!(r#"CREATE DATABASE "{}""#, escaped_name);

    client
        .execute(&query, &[])
        .await
        .with_context(|| format!("Failed to create database '{}'", name))?;

    println!("Database '{}' created successfully", name);
    Ok(())
}

async fn list_postgres_tables(
    db_name: &str,
    host: &str,
    port: u16,
    user: &str,
    password: Option<&str>,
) -> Result<()> {
    let password = password.unwrap_or("");
    let connection_string = if password.is_empty() {
        format!("host={} port={} user={} dbname={}", host, port, user, db_name)
    } else {
        format!("host={} port={} user={} password={} dbname={}", host, port, user, password, db_name)
    };

    let (client, connection) = tokio_postgres::connect(&connection_string, tokio_postgres::NoTls)
        .await
        .with_context(|| format!("Failed to connect to database '{}'", db_name))?;

    tokio::spawn(async move {
        if let Err(e) = connection.await {
            eprintln!("Connection error: {}", e);
        }
    });

    // Query to list all tables in the current database
    // Using information_schema to get user tables (excluding system tables)
    let rows = client
        .query(
            "SELECT table_name FROM information_schema.tables WHERE table_schema = 'public' ORDER BY table_name",
            &[],
        )
        .await
        .context("Failed to query tables")?;

    println!("Tables in database '{}' on {}:{}:", db_name, host, port);
    let count = rows.len();
    for row in rows {
        let table_name: String = row.get(0);
        println!("  - {}", table_name);
    }
    println!("\nTotal: {} table(s)", count);

    Ok(())
}

fn confirm_action(prompt: &str) -> Result<bool> {
    let mut rl = DefaultEditor::new().context("Failed to initialize readline")?;
    loop {
        match rl.readline(prompt) {
            Ok(line) => {
                let trimmed = line.trim().to_lowercase();
                match trimmed.as_str() {
                    "y" | "yes" => return Ok(true),
                    "n" | "no" => return Ok(false),
                    "" => return Ok(false),
                    _ => {
                        println!("Please enter 'y' or 'n'");
                        continue;
                    }
                }
            }
            Err(rustyline::error::ReadlineError::Interrupted) => {
                return Ok(false);
            }
            Err(e) => {
                return Err(anyhow::anyhow!("Readline error: {}", e));
            }
        }
    }
}

async fn delete_postgres_database(
    db_name: &str,
    host: &str,
    port: u16,
    user: &str,
    password: Option<&str>,
) -> Result<()> {
    println!("WARNING: This will permanently delete the database '{}'", db_name);
    let confirmed = confirm_action("Are you sure you want to delete this database? (y/N): ")?;
    
    if !confirmed {
        println!("Deletion cancelled.");
        return Ok(());
    }
    
    let password = password.unwrap_or("");
    let connection_string = if password.is_empty() {
        format!("host={} port={} user={} dbname=postgres", host, port, user)
    } else {
        format!("host={} port={} user={} password={} dbname=postgres", host, port, user, password)
    };

    let (client, connection) = tokio_postgres::connect(&connection_string, tokio_postgres::NoTls)
        .await
        .context("Failed to connect to PostgreSQL")?;

    tokio::spawn(async move {
        if let Err(e) = connection.await {
            eprintln!("Connection error: {}", e);
        }
    });

    // Terminate all connections to the database first
    let terminate_query = format!(
        "SELECT pg_terminate_backend(pid) FROM pg_stat_activity WHERE datname = '{}' AND pid <> pg_backend_pid()",
        db_name.replace('\'', "''")
    );
    let _ = client.execute(&terminate_query, &[]).await;

    // Escape the database name to prevent SQL injection
    let escaped_name = db_name.replace('"', "\"\"");
    let query = format!(r#"DROP DATABASE "{}""#, escaped_name);

    client
        .execute(&query, &[])
        .await
        .with_context(|| format!("Failed to delete database '{}'", db_name))?;

    println!("Database '{}' deleted successfully", db_name);
    Ok(())
}

async fn list_postgres_table_rows(
    db_name: &str,
    table_name: &str,
    limit: usize,
    where_clause: Option<&str>,
    order_clause: Option<&str>,
    host: &str,
    port: u16,
    user: &str,
    password: Option<&str>,
) -> Result<()> {
    let password = password.unwrap_or("");
    let connection_string = if password.is_empty() {
        format!("host={} port={} user={} dbname={}", host, port, user, db_name)
    } else {
        format!("host={} port={} user={} password={} dbname={}", host, port, user, password, db_name)
    };

    let (client, connection) = tokio_postgres::connect(&connection_string, tokio_postgres::NoTls)
        .await
        .with_context(|| format!("Failed to connect to database '{}'", db_name))?;

    tokio::spawn(async move {
        if let Err(e) = connection.await {
            eprintln!("Connection error: {}", e);
        }
    });

    // Build query with WHERE and ORDER BY clauses
    let escaped_table = table_name.replace('"', "\"\"");
    let mut query = format!(r#"SELECT * FROM "{}""#, escaped_table);
    
    if let Some(where_condition) = where_clause {
        query.push_str(" WHERE ");
        query.push_str(where_condition.trim());
    }
    
    if let Some(order_by) = order_clause {
        query.push_str(" ORDER BY ");
        query.push_str(order_by.trim());
    }
    
    query.push_str(&format!(" LIMIT {}", limit));

    let rows = client
        .query(&query, &[])
        .await
        .with_context(|| format!("Failed to query table '{}'", table_name))?;

    if rows.is_empty() {
        println!("Table '{}' is empty", table_name);
        return Ok(());
    }

    let row_count = rows.len();

    // Get column names
    let columns: Vec<String> = rows[0]
        .columns()
        .iter()
        .map(|col| col.name().to_string())
        .collect();

    // Print header
    for (i, col) in columns.iter().enumerate() {
        if i > 0 {
            print!(" | ");
        }
        print!("{}", col);
    }
    println!();

    // Print separator
    for (i, col) in columns.iter().enumerate() {
        if i > 0 {
            print!("-+-");
        }
        print!("{}", "-".repeat(col.len().max(10)));
    }
    println!();

    // Print rows
    for row in rows {
        for (i, _col) in columns.iter().enumerate() {
            if i > 0 {
                print!(" | ");
            }
            // Try to get value as string, with fallback for other types
            let value = match row.try_get::<_, Option<String>>(i) {
                Ok(Some(v)) => v,
                Ok(None) => "NULL".to_string(),
                Err(_) => {
                    // Try other common types
                    if let Ok(Some(v)) = row.try_get::<_, Option<i32>>(i) {
                        v.to_string()
                    } else if let Ok(Some(v)) = row.try_get::<_, Option<i64>>(i) {
                        v.to_string()
                    } else if let Ok(Some(v)) = row.try_get::<_, Option<bool>>(i) {
                        v.to_string()
                    } else if let Ok(Some(v)) = row.try_get::<_, Option<f64>>(i) {
                        v.to_string()
                    } else {
                        "NULL".to_string()
                    }
                }
            };
            print!("{}", value);
        }
        println!();
    }

    println!("\n{} row(s) shown", row_count);
    Ok(())
}

async fn delete_postgres_table(
    db_name: &str,
    table_name: &str,
    host: &str,
    port: u16,
    user: &str,
    password: Option<&str>,
) -> Result<()> {
    println!("WARNING: This will permanently delete the table '{}' in database '{}'", table_name, db_name);
    let confirmed = confirm_action("Are you sure you want to delete this table? (y/N): ")?;
    
    if !confirmed {
        println!("Deletion cancelled.");
        return Ok(());
    }
    
    let password = password.unwrap_or("");
    let connection_string = if password.is_empty() {
        format!("host={} port={} user={} dbname={}", host, port, user, db_name)
    } else {
        format!("host={} port={} user={} password={} dbname={}", host, port, user, password, db_name)
    };

    let (client, connection) = tokio_postgres::connect(&connection_string, tokio_postgres::NoTls)
        .await
        .with_context(|| format!("Failed to connect to database '{}'", db_name))?;

    tokio::spawn(async move {
        if let Err(e) = connection.await {
            eprintln!("Connection error: {}", e);
        }
    });

    // Escape table name to prevent SQL injection
    let escaped_table = table_name.replace('"', "\"\"");
    let query = format!(r#"DROP TABLE "{}""#, escaped_table);

    client
        .execute(&query, &[])
        .await
        .with_context(|| format!("Failed to delete table '{}'", table_name))?;

    println!("Table '{}' deleted successfully", table_name);
    Ok(())
}

async fn describe_postgres_table(
    db_name: &str,
    table_name: &str,
    host: &str,
    port: u16,
    user: &str,
    password: Option<&str>,
) -> Result<()> {
    let password = password.unwrap_or("");
    let connection_string = if password.is_empty() {
        format!("host={} port={} user={} dbname={}", host, port, user, db_name)
    } else {
        format!("host={} port={} user={} password={} dbname={}", host, port, user, password, db_name)
    };

    let (client, connection) = tokio_postgres::connect(&connection_string, tokio_postgres::NoTls)
        .await
        .with_context(|| format!("Failed to connect to database '{}'", db_name))?;

    tokio::spawn(async move {
        if let Err(e) = connection.await {
            eprintln!("Connection error: {}", e);
        }
    });

    // Escape table name to prevent SQL injection
    let escaped_table = table_name.replace('\'', "''");
    let query = format!(
        r#"
        SELECT 
            column_name,
            data_type,
            character_maximum_length,
            is_nullable,
            column_default
        FROM information_schema.columns
        WHERE table_schema = 'public' AND table_name = '{}'
        ORDER BY ordinal_position
        "#,
        escaped_table
    );

    let rows = client
        .query(&query, &[])
        .await
        .with_context(|| format!("Failed to query table schema for '{}'", table_name))?;

    if rows.is_empty() {
        return Err(anyhow::anyhow!("Table '{}' not found in database '{}'", table_name, db_name));
    }

    println!("Schema for table '{}' in database '{}':", table_name, db_name);
    println!();
    
    // Print header
    println!("{:<20} | {:<20} | {:<10} | {:<10} | {}", "Column", "Type", "Length", "Nullable", "Default");
    println!("{}", "-".repeat(100));

    // Print rows
    for row in rows {
        let column_name: String = row.get(0);
        let data_type: String = row.get(1);
        let max_length: Option<i32> = row.get(2);
        let is_nullable: String = row.get(3);
        let default: Option<String> = row.get(4);

        let length_str = max_length.map(|l| l.to_string()).unwrap_or_else(|| "-".to_string());
        let default_str = default.unwrap_or_else(|| "-".to_string());
        
        println!(
            "{:<20} | {:<20} | {:<10} | {:<10} | {}",
            column_name, data_type, length_str, is_nullable, default_str
        );
    }

    Ok(())
}

async fn execute_postgres_query(
    db_name: &str,
    sql: &str,
    host: &str,
    port: u16,
    user: &str,
    password: Option<&str>,
) -> Result<()> {
    let password = password.unwrap_or("");
    let connection_string = if password.is_empty() {
        format!("host={} port={} user={} dbname={}", host, port, user, db_name)
    } else {
        format!("host={} port={} user={} password={} dbname={}", host, port, user, password, db_name)
    };

    let (client, connection) = tokio_postgres::connect(&connection_string, tokio_postgres::NoTls)
        .await
        .with_context(|| format!("Failed to connect to database '{}'", db_name))?;

    tokio::spawn(async move {
        if let Err(e) = connection.await {
            eprintln!("Connection error: {}", e);
        }
    });

    // Try to execute as a query first (SELECT-like statements)
    let rows_result = client.query(sql, &[]).await;
    
    match rows_result {
        Ok(rows) => {
            // This is a SELECT-like query that returns rows
            let row_count = rows.len();
            if row_count == 0 {
                println!("Query executed successfully. No rows returned.");
                return Ok(());
            }

            // Print column headers
            let columns: Vec<String> = rows[0]
                .columns()
                .iter()
                .map(|col| col.name().to_string())
                .collect();
            
            // Print header
            for (i, col) in columns.iter().enumerate() {
                if i > 0 {
                    print!(" | ");
                }
                print!("{}", col);
            }
            println!();
            
            // Print separator
            for (i, col) in columns.iter().enumerate() {
                if i > 0 {
                    print!("-+-");
                }
                print!("{}", "-".repeat(col.len().max(10)));
            }
            println!();

            // Print rows
            for row in rows {
                for (i, _col) in columns.iter().enumerate() {
                    if i > 0 {
                        print!(" | ");
                    }
                    let value = if row.get::<_, Option<String>>(i).is_some() {
                        row.get::<_, Option<String>>(i).unwrap_or_default()
                    } else if row.get::<_, Option<i32>>(i).is_some() {
                        row.get::<_, Option<i32>>(i).map(|v| v.to_string()).unwrap_or_default()
                    } else if row.get::<_, Option<i64>>(i).is_some() {
                        row.get::<_, Option<i64>>(i).map(|v| v.to_string()).unwrap_or_default()
                    } else if row.get::<_, Option<bool>>(i).is_some() {
                        row.get::<_, Option<bool>>(i).map(|v| v.to_string()).unwrap_or_default()
                    } else if row.get::<_, Option<f64>>(i).is_some() {
                        row.get::<_, Option<f64>>(i).map(|v| v.to_string()).unwrap_or_default()
                    } else {
                        // Fallback: try to get as string or show NULL
                        match row.try_get::<_, String>(i) {
                            Ok(v) => v,
                            Err(_) => "NULL".to_string(),
                        }
                    };
                    print!("{}", value);
                }
                println!();
            }
            
            println!("\n{} row(s) returned", row_count);
        }
        Err(_) => {
            // Try as an execute statement (INSERT, UPDATE, DELETE, etc.)
            let affected = client.execute(sql, &[]).await
                .with_context(|| format!("Failed to execute SQL query"))?;
            
            println!("Query executed successfully. {} row(s) affected.", affected);
        }
    }

    Ok(())
}

async fn list_dynamodb_tables(
    endpoint_url: &str,
    region: &str,
    access_key: Option<&str>,
    secret_key: Option<&str>,
) -> Result<()> {
    let mut config = aws_config::defaults(aws_config::BehaviorVersion::latest())
        .region(aws_config::Region::new(region.to_string()))
        .endpoint_url(endpoint_url);

    if let (Some(ak), Some(sk)) = (access_key, secret_key) {
        let credentials = Credentials::new(
            ak,
            sk,
            None,
            None,
            "db-tool",
        );
        config = config.credentials_provider(credentials);
    }

    let config = config.load().await;
    let client = aws_sdk_dynamodb::Client::new(&config);

    let mut tables = Vec::new();
    let mut last_evaluated_table_name = None;

    loop {
        let mut request = client.list_tables();
        if let Some(last_table) = last_evaluated_table_name {
            request = request.exclusive_start_table_name(last_table);
        }

        let response = request
            .send()
            .await
            .context("Failed to list DynamoDB tables")?;

        if let Some(ref table_names) = response.table_names {
            tables.extend_from_slice(table_names);
        }

        last_evaluated_table_name = response.last_evaluated_table_name().map(|s| s.to_string());
        if last_evaluated_table_name.is_none() {
            break;
        }
    }

    tables.sort();

    println!("DynamoDB tables at {}:", endpoint_url);
    for table in &tables {
        println!("  - {}", table);
    }
    println!("\nTotal: {} table(s)", tables.len());

    Ok(())
}

async fn create_dynamodb_table(
    name: &str,
    endpoint_url: &str,
    region: &str,
    access_key: Option<&str>,
    secret_key: Option<&str>,
) -> Result<()> {
    let mut config = aws_config::defaults(aws_config::BehaviorVersion::latest())
        .region(aws_config::Region::new(region.to_string()))
        .endpoint_url(endpoint_url);

    if let (Some(ak), Some(sk)) = (access_key, secret_key) {
        let credentials = Credentials::new(
            ak,
            sk,
            None,
            None,
            "db-tool",
        );
        config = config.credentials_provider(credentials);
    }

    let config = config.load().await;
    let client = aws_sdk_dynamodb::Client::new(&config);

    let table_name = name.to_string();

    // Define PK as partition key and SK as sort key
    let key_schema = vec![
        KeySchemaElement::builder()
            .attribute_name("PK")
            .key_type(KeyType::Hash)
            .build()
            .context("Failed to build PK key schema")?,
        KeySchemaElement::builder()
            .attribute_name("SK")
            .key_type(KeyType::Range)
            .build()
            .context("Failed to build SK key schema")?,
    ];

    let attribute_definitions = vec![
        AttributeDefinition::builder()
            .attribute_name("PK")
            .attribute_type(ScalarAttributeType::S)
            .build()
            .context("Failed to build PK attribute definition")?,
        AttributeDefinition::builder()
            .attribute_name("SK")
            .attribute_type(ScalarAttributeType::S)
            .build()
            .context("Failed to build SK attribute definition")?,
    ];

    let provisioned_throughput = ProvisionedThroughput::builder()
        .read_capacity_units(25)
        .write_capacity_units(25)
        .build()
        .context("Failed to build provisioned throughput")?;

    client
        .create_table()
        .table_name(&table_name)
        .set_key_schema(Some(key_schema))
        .set_attribute_definitions(Some(attribute_definitions))
        .provisioned_throughput(provisioned_throughput)
        .send()
        .await
        .with_context(|| format!("Failed to create DynamoDB table '{}'", name))?;

    println!("Table '{}' created successfully with PK (partition key) and SK (sort key)", name);
    Ok(())
}

fn attribute_value_to_json(value: &AttributeValue) -> serde_json::Value {
    if let Some(s) = value.as_s().ok() {
        serde_json::Value::String(s.to_string())
    } else if let Some(n) = value.as_n().ok() {
        serde_json::Value::String(n.to_string())
    } else if let Ok(b) = value.as_bool() {
        serde_json::Value::Bool(*b)
    } else if let Ok(blob) = value.as_b() {
        use base64::{Engine as _, engine::general_purpose};
        serde_json::Value::String(general_purpose::STANDARD.encode(blob))
    } else if let Ok(list) = value.as_l() {
        serde_json::Value::Array(list.iter().map(attribute_value_to_json).collect())
    } else if let Ok(map) = value.as_m() {
        let mut json_map = serde_json::Map::new();
        for (k, v) in map {
            json_map.insert(k.to_string(), attribute_value_to_json(v));
        }
        serde_json::Value::Object(json_map)
    } else if value.as_null().is_ok() {
        serde_json::Value::Null
    } else if let Some(ss) = value.as_ss().ok() {
        serde_json::Value::Array(ss.iter().map(|s| serde_json::Value::String(s.to_string())).collect())
    } else if let Some(ns) = value.as_ns().ok() {
        serde_json::Value::Array(ns.iter().map(|n| serde_json::Value::String(n.to_string())).collect())
    } else if let Some(bs) = value.as_bs().ok() {
        use base64::{Engine as _, engine::general_purpose};
        serde_json::Value::Array(bs.iter().map(|b| serde_json::Value::String(general_purpose::STANDARD.encode(b))).collect())
    } else {
        serde_json::Value::String("(unknown type)".to_string())
    }
}

fn print_item(item: &std::collections::HashMap<String, AttributeValue>) {
    let mut json_map = serde_json::Map::new();
    for (k, v) in item {
        json_map.insert(k.to_string(), attribute_value_to_json(v));
    }
    let json_value = serde_json::Value::Object(json_map);
    println!("{}", serde_json::to_string_pretty(&json_value).unwrap_or_else(|_| "{}".to_string()));
}

async fn query_dynamodb_items(
    table_name: &str,
    pk: &str,
    sk: Option<&str>,
    endpoint_url: &str,
    region: &str,
    access_key: Option<&str>,
    secret_key: Option<&str>,
) -> Result<()> {
    let mut config = aws_config::defaults(aws_config::BehaviorVersion::latest())
        .region(aws_config::Region::new(region.to_string()))
        .endpoint_url(endpoint_url);

    if let (Some(ak), Some(sk_cred)) = (access_key, secret_key) {
        let credentials = Credentials::new(
            ak,
            sk_cred,
            None,
            None,
            "db-tool",
        );
        config = config.credentials_provider(credentials);
    }

    let config = config.load().await;
    let client = aws_sdk_dynamodb::Client::new(&config);

    let mut request = client
        .query()
        .table_name(table_name);

    let mut attr_values = std::collections::HashMap::new();
    attr_values.insert(":pk".to_string(), AttributeValue::S(pk.to_string()));

    if let Some(sort_key) = sk {
        request = request.key_condition_expression("PK = :pk AND SK = :sk");
        attr_values.insert(":sk".to_string(), AttributeValue::S(sort_key.to_string()));
    } else {
        request = request.key_condition_expression("PK = :pk");
    }

    for (k, v) in attr_values {
        request = request.expression_attribute_values(k, v);
    }

    let response = request
        .send()
        .await
        .with_context(|| format!("Failed to query table '{}'", table_name))?;

    if let Some(items) = response.items {
        if items.is_empty() {
            println!("No items found");
            return Ok(());
        }

        println!("Found {} item(s):\n", items.len());
        for (i, item) in items.iter().enumerate() {
            if i > 0 {
                println!();
            }
            print_item(item);
        }
    } else {
        println!("No items found");
    }

    Ok(())
}

async fn get_dynamodb_item(
    table_name: &str,
    pk: &str,
    sk: &str,
    endpoint_url: &str,
    region: &str,
    access_key: Option<&str>,
    secret_key: Option<&str>,
) -> Result<()> {
    let mut config = aws_config::defaults(aws_config::BehaviorVersion::latest())
        .region(aws_config::Region::new(region.to_string()))
        .endpoint_url(endpoint_url);

    if let (Some(ak), Some(sk_cred)) = (access_key, secret_key) {
        let credentials = Credentials::new(
            ak,
            sk_cred,
            None,
            None,
            "db-tool",
        );
        config = config.credentials_provider(credentials);
    }

    let config = config.load().await;
    let client = aws_sdk_dynamodb::Client::new(&config);

    let mut key = std::collections::HashMap::new();
    key.insert("PK".to_string(), AttributeValue::S(pk.to_string()));
    key.insert("SK".to_string(), AttributeValue::S(sk.to_string()));

    let response = client
        .get_item()
        .table_name(table_name)
        .set_key(Some(key))
        .send()
        .await
        .with_context(|| format!("Failed to get item from table '{}'", table_name))?;

    if let Some(item) = response.item {
        print_item(&item);
    } else {
        println!("Item not found");
    }

    Ok(())
}

async fn scan_dynamodb_table(
    table_name: &str,
    limit: i32,
    endpoint_url: &str,
    region: &str,
    access_key: Option<&str>,
    secret_key: Option<&str>,
) -> Result<()> {
    let mut config = aws_config::defaults(aws_config::BehaviorVersion::latest())
        .region(aws_config::Region::new(region.to_string()))
        .endpoint_url(endpoint_url);

    if let (Some(ak), Some(sk)) = (access_key, secret_key) {
        let credentials = Credentials::new(
            ak,
            sk,
            None,
            None,
            "db-tool",
        );
        config = config.credentials_provider(credentials);
    }

    let config = config.load().await;
    let client = aws_sdk_dynamodb::Client::new(&config);

    let mut items = Vec::new();
    let mut last_evaluated_key = None;

    loop {
        let mut request = client
            .scan()
            .table_name(table_name)
            .limit(limit);

        if let Some(lek) = last_evaluated_key {
            request = request.set_exclusive_start_key(Some(lek));
        }

        let response = request
            .send()
            .await
            .with_context(|| format!("Failed to scan table '{}'", table_name))?;

        if let Some(response_items) = response.items {
            items.extend(response_items);
        }

        last_evaluated_key = response.last_evaluated_key;
        if last_evaluated_key.is_none() || items.len() >= limit as usize {
            break;
        }
    }

    if items.is_empty() {
        println!("Table '{}' is empty", table_name);
        return Ok(());
    }

    println!("Found {} item(s) in table '{}':\n", items.len().min(limit as usize), table_name);
    for (i, item) in items.iter().take(limit as usize).enumerate() {
        if i > 0 {
            println!();
        }
        print_item(item);
    }

    Ok(())
}

async fn delete_dynamodb_table(
    table_name: &str,
    endpoint_url: &str,
    region: &str,
    access_key: Option<&str>,
    secret_key: Option<&str>,
) -> Result<()> {
    println!("WARNING: This will permanently delete the table '{}'", table_name);
    let confirmed = confirm_action("Are you sure you want to delete this table? (y/N): ")?;
    
    if !confirmed {
        println!("Deletion cancelled.");
        return Ok(());
    }
    
    let mut config = aws_config::defaults(aws_config::BehaviorVersion::latest())
        .region(aws_config::Region::new(region.to_string()))
        .endpoint_url(endpoint_url);

    if let (Some(ak), Some(sk)) = (access_key, secret_key) {
        let credentials = Credentials::new(
            ak,
            sk,
            None,
            None,
            "db-tool",
        );
        config = config.credentials_provider(credentials);
    }

    let config = config.load().await;
    let client = aws_sdk_dynamodb::Client::new(&config);

    client
        .delete_table()
        .table_name(table_name)
        .send()
        .await
        .with_context(|| format!("Failed to delete DynamoDB table '{}'", table_name))?;

    println!("Table '{}' deleted successfully", table_name);
    Ok(())
}

#[derive(serde::Deserialize)]
struct GitHubRelease {
    tag_name: String,
    assets: Vec<GitHubAsset>,
}

#[derive(serde::Deserialize)]
struct GitHubAsset {
    name: String,
    browser_download_url: String,
}

async fn upgrade_binary(force: bool) -> Result<()> {
    const GITHUB_REPO: &str = "NaveenNeti/db";
    const CURRENT_VERSION: &str = env!("CARGO_PKG_VERSION");
    
    println!("Checking for updates...");
    println!("Current version: {}", CURRENT_VERSION);
    
    // Fetch latest release from GitHub
    let client = reqwest::Client::new();
    let url = format!("https://api.github.com/repos/{}/releases/latest", GITHUB_REPO);
    
    let response = client
        .get(&url)
        .header("User-Agent", "db-cli-updater")
        .send()
        .await
        .context("Failed to fetch release information from GitHub")?;
    
    if !response.status().is_success() {
        return Err(anyhow::anyhow!(
            "Failed to fetch release information: HTTP {}",
            response.status()
        ));
    }
    
    let release: GitHubRelease = response
        .json()
        .await
        .context("Failed to parse release information")?;
    
    let latest_version = release.tag_name.trim_start_matches('v');
    println!("Latest version: {}", latest_version);
    
    // Compare versions
    let current = semver::Version::parse(CURRENT_VERSION)
        .context("Failed to parse current version")?;
    let latest = semver::Version::parse(latest_version)
        .context("Failed to parse latest version")?;
    
    if latest <= current && !force {
        println!("✓ You are already on the latest version!");
        return Ok(());
    }
    
    if latest <= current && force {
        println!("Force upgrade requested, proceeding...");
    } else {
        println!("New version available! Upgrading from {} to {}...", CURRENT_VERSION, latest_version);
    }
    
    // Determine platform-specific binary name
    let target_triple = std::env::consts::ARCH;
    let target_os = std::env::consts::OS;
    let binary_name = match (target_os, target_triple) {
        ("macos", "aarch64") => "db-aarch64-apple-darwin",
        ("macos", "x86_64") => "db-x86_64-apple-darwin",
        ("linux", "x86_64") => "db-x86_64-unknown-linux-gnu",
        ("linux", "aarch64") => "db-aarch64-unknown-linux-gnu",
        ("windows", "x86_64") => "db-x86_64-pc-windows-msvc.exe",
        _ => {
            return Err(anyhow::anyhow!(
                "Unsupported platform: {} on {}",
                target_os,
                target_triple
            ));
        }
    };
    
    // Find the matching asset
    let asset = release.assets
        .iter()
        .find(|a| a.name.contains(binary_name))
        .ok_or_else(|| anyhow::anyhow!(
            "No binary found for platform {} on {}. Available assets: {}",
            target_os,
            target_triple,
            release.assets.iter().map(|a| a.name.clone()).collect::<Vec<String>>().join(", ")
        ))?;
    
    println!("Downloading {}...", asset.name);
    
    // Download the binary
    let download_response = client
        .get(&asset.browser_download_url)
        .header("User-Agent", "db-cli-updater")
        .send()
        .await
        .context("Failed to download binary")?;
    
    if !download_response.status().is_success() {
        return Err(anyhow::anyhow!(
            "Failed to download binary: HTTP {}",
            download_response.status()
        ));
    }
    
    let binary_data = download_response
        .bytes()
        .await
        .context("Failed to read binary data")?;
    
    // Get current binary path
    let current_exe = std::env::current_exe()
        .context("Failed to get current executable path")?;
    
    // Create backup
    let backup_path = current_exe.with_extension(format!("{}.bak", CURRENT_VERSION));
    println!("Creating backup at {:?}...", backup_path);
    std::fs::copy(&current_exe, &backup_path)
        .with_context(|| format!("Failed to create backup at {:?}", backup_path))?;
    
    // Write new binary
    println!("Installing new version...");
    std::fs::write(&current_exe, &binary_data)
        .with_context(|| format!("Failed to write new binary to {:?}", current_exe))?;
    
    // Make executable (Unix-like systems)
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mut perms = std::fs::metadata(&current_exe)
            .context("Failed to get file metadata")?
            .permissions();
        perms.set_mode(0o755);
        std::fs::set_permissions(&current_exe, perms)
            .context("Failed to set executable permissions")?;
    }
    
    println!("✓ Successfully upgraded to version {}!", latest_version);
    println!("Backup saved at: {:?}", backup_path);
    println!("\nPlease restart your terminal or run the new version to use the updated binary.");
    
    Ok(())
}
