# db

A command-line database management tool for PostgreSQL and DynamoDB, written in Rust.

## Features

- **PostgreSQL Operations**
  - List all databases
  - Create new databases
  - Database-specific operations (list tables, delete database)
  - Table-specific operations (list rows, describe schema, delete table, custom queries)
  - Interactive configuration

- **DynamoDB Operations**
  - List all tables
  - Create new tables (with PK/SK schema)
  - Query items by partition key (and optionally sort key)
  - Get single items by primary key
  - Scan tables with optional limits
  - Delete tables (with confirmation)
  - Interactive configuration

- **Configuration Management**
  - Persistent configuration stored in `~/.db/config.toml`
  - Command-line arguments override config file settings
  - Environment variable support (e.g., `PGPASSWORD`)

- **Self-Upgrade**
  - Built-in upgrade command to check and install latest version from GitHub
  - Automatic platform detection and binary selection

## Installation

### Prerequisites

- Rust toolchain (latest stable version)
- PostgreSQL client libraries (for PostgreSQL operations)
- DynamoDB access (local or AWS)

### Build

```bash
cargo build --release
```

The binary will be available at `target/release/db`.

## Usage

### PostgreSQL Commands

#### List databases
```bash
db ps ls
```

With custom connection settings:
```bash
db ps ls --host localhost --port 5432 --user postgres
```

#### Create a database
```bash
db ps create my_database
```

#### Configure PostgreSQL settings
```bash
db ps config
```

This will interactively prompt you for connection settings and save them to `~/.db/config.toml`.

#### Database Operations

Work with a specific database using `db ps <dbName>`:

**List tables in a database:**
```bash
db ps my_database ls
```

**Delete a database (with confirmation):**
```bash
db ps my_database delete
```

#### Table Operations

Work with a specific table using `db ps <dbName>.<tableName>`:

**List rows from a table (default: 10 rows):**
```bash
db ps my_database.users ls
```

**List specific number of rows:**
```bash
db ps my_database.users ls --limit 50
```

**List rows with filtering and sorting:**
```bash
# Using WHERE clause
db ps my_database.users ls --where "status = 'active'"

# Using WHERE and ORDER BY clauses
db ps my_database.users ls --where "created_at > '2024-01-01'" --order "created_at DESC"

# Using ORDER BY only
db ps my_database.users ls --order "name ASC" --limit 20
```

**Describe table schema:**
```bash
db ps my_database.users desc
```

This shows column names, data types, lengths, nullable status, and default values.

**Delete a table (with confirmation):**
```bash
db ps my_database.users delete
```

**Note:** All delete operations require confirmation before execution.

### DynamoDB Commands

#### List tables
```bash
db ddb ls
```

With custom connection settings:
```bash
db ddb ls --endpoint-url http://localhost:8000 --region us-east-1
```

#### Create a table
```bash
db ddb create my_table
```

This creates a table with:
- Partition key: `PK` (String)
- Sort key: `SK` (String)
- Provisioned throughput: 25 read/write capacity units

#### Configure DynamoDB settings
```bash
db ddb config
```

#### Table Operations

Work with a specific table using `db ddb <tableName>`:

**Query items by partition key (PK) and optionally sort key (SK):**
```bash
# Query by partition key only
db ddb users query user123

# Query by partition key and sort key
db ddb users query user123 order#456
```

**Get a single item by its primary key (PK + SK):**
```bash
db ddb users get user123 order#456
```

**Scan all items in a table (with optional limit, default: 100):**
```bash
# Scan with default limit (100 items)
db ddb users scan

# Scan with custom limit
db ddb users scan --limit 10
```

**Delete a table (with confirmation):**
```bash
db ddb users delete
```

**Note:** All DynamoDB read operations output items as pretty-printed JSON for easy reading. Delete operations require confirmation before execution.

## Configuration

Configuration is stored in `~/.db/config.toml`. You can create this file manually or use the interactive `config` commands.

Example configuration:

```toml
[postgres]
host = "localhost"
port = 5432
user = "postgres"
password = "your_password"

[dynamodb]
endpoint_url = "http://localhost:8000"
region = "us-east-1"
access_key = "dummy"
secret_key = "dummy"
```

### Configuration Priority

1. Command-line arguments (highest priority)
2. Configuration file (`~/.db/config.toml`)
3. Environment variables (e.g., `PGPASSWORD` for PostgreSQL)
4. Default values (lowest priority)

### Default Values

**PostgreSQL:**
- Host: `localhost`
- Port: `5432`
- User: `postgres`

**DynamoDB:**
- Endpoint URL: `http://localhost:8000`
- Region: `us-east-1`

## Examples

### Local PostgreSQL
```bash
# List databases
db ps ls

# Create a new database
db ps create myapp_db

# List tables in a database
db ps myapp_db ls

# List rows from a table
db ps myapp_db.users ls

# List rows with filtering
db ps myapp_db.users ls --where "age > 18" --limit 20

# Describe table schema
db ps myapp_db.users desc

# Delete a table (with confirmation)
db ps myapp_db.users delete

# Delete a database (with confirmation)
db ps myapp_db delete

# Configure settings
db ps config
```

### Local DynamoDB (DynamoDB Local)
```bash
# List tables
db ddb ls --endpoint-url http://localhost:8000

# Create a table
db ddb create users

# Query items by partition key
db ddb users query user123

# Query items by partition key and sort key
db ddb users query user123 order#456

# Get a specific item
db ddb users get user123 order#456

# Scan table (first 100 items)
db ddb users scan

# Scan table with custom limit
db ddb users scan --limit 10

# Delete a table (with confirmation)
db ddb users delete

# Configure settings
db ddb config
```

### AWS DynamoDB
```bash
# List tables in AWS
db ddb ls --endpoint-url https://dynamodb.us-east-1.amazonaws.com \
          --region us-east-1 \
          --access-key YOUR_ACCESS_KEY \
          --secret-key YOUR_SECRET_KEY

# Or configure once and use
db ddb config
db ddb ls

# Query items
db ddb users query user123

# Get item
db ddb users get user123 order#456

# Scan table
db ddb users scan --limit 50

# Delete a table (with confirmation)
db ddb users delete
```

## Upgrading

The `db` tool includes a built-in upgrade command that checks GitHub releases and updates to the latest version:

```bash
# Check for updates and upgrade if available
db upgrade

# Force upgrade even if already on latest version
db upgrade --force
```

The upgrade command will:
1. Check the latest release from GitHub (https://github.com/NaveenNeti/db)
2. Compare versions and download if a newer version is available
3. Create a backup of the current binary
4. Replace the binary with the new version
5. Set proper executable permissions

**Note:** For the upgrade command to work, you need to create GitHub releases with platform-specific binaries attached. See the [Release Setup Guide](#release-setup) below.

### Release Setup

To enable automatic upgrades, create GitHub releases with binaries named according to platform:

- `db-aarch64-apple-darwin` - macOS ARM64
- `db-x86_64-apple-darwin` - macOS Intel
- `db-x86_64-unknown-linux-gnu` - Linux x86_64
- `db-aarch64-unknown-linux-gnu` - Linux ARM64
- `db-x86_64-pc-windows-msvc.exe` - Windows x86_64

The release tag should follow semantic versioning (e.g., `v0.1.0`, `v1.2.3`).

## Security Notes

- Passwords and keys are masked in interactive prompts
- Configuration file permissions should be restricted (chmod 600)
- Consider using environment variables for sensitive credentials in production

## License

[Add your license here]

