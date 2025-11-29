# Agent Integration Guide

This document describes how AI agents and automation tools can interact with the `db` CLI tool.

## Overview

The `db` tool is designed to be agent-friendly with:
- Consistent command-line interface
- Predictable output formats
- Non-interactive operation support
- Clear error messages

## Command Reference for Agents

### PostgreSQL Operations

#### List Databases
```bash
db ps ls [--host HOST] [--port PORT] [--user USER] [--password PASSWORD]
```

**Output Format:**
```
PostgreSQL databases on HOST:PORT:
  - database1
  - database2
  - database3

Total: 3 database(s)
```

**Exit Codes:**
- `0`: Success
- Non-zero: Error (check stderr for details)

#### Create Database
```bash
db ps create DATABASE_NAME [--host HOST] [--port PORT] [--user USER] [--password PASSWORD]
```

**Output Format:**
```
Database 'DATABASE_NAME' created successfully
```

**Exit Codes:**
- `0`: Success
- Non-zero: Error (database may already exist or connection failed)

### DynamoDB Operations

#### List Tables
```bash
db ddb ls [--endpoint-url URL] [--region REGION] [--access-key KEY] [--secret-key SECRET]
```

**Output Format:**
```
DynamoDB tables at ENDPOINT_URL:
  - table1
  - table2
  - table3

Total: 3 table(s)
```

**Exit Codes:**
- `0`: Success
- Non-zero: Error (check stderr for details)

#### Create Table
```bash
db ddb create TABLE_NAME [--endpoint-url URL] [--region REGION] [--access-key KEY] [--secret-key SECRET]
```

**Output Format:**
```
Table 'TABLE_NAME' created successfully with PK (partition key) and SK (sort key)
```

**Exit Codes:**
- `0`: Success
- Non-zero: Error (table may already exist or connection failed)

## Configuration for Agents

### Option 1: Configuration File

Agents can pre-configure settings by creating `~/.db/config.toml`:

```toml
[postgres]
host = "localhost"
port = 5432
user = "postgres"
password = "password"

[dynamodb]
endpoint_url = "http://localhost:8000"
region = "us-east-1"
access_key = "key"
secret_key = "secret"
```

### Option 2: Environment Variables

For PostgreSQL, agents can use the `PGPASSWORD` environment variable:

```bash
export PGPASSWORD="password"
db ps ls
```

### Option 3: Command-Line Arguments

All settings can be provided via command-line arguments for maximum flexibility.

## Agent Usage Patterns

### Pattern 1: Check Database Existence

```bash
# List databases and check if target exists
if db ps ls | grep -q "target_db"; then
    echo "Database exists"
else
    db ps create target_db
fi
```

### Pattern 2: Idempotent Table Creation

```bash
# Try to create table, ignore error if exists
db ddb create my_table 2>/dev/null || true
```

### Pattern 3: Batch Operations

```bash
# Create multiple databases
for db in db1 db2 db3; do
    db ps create "$db"
done
```

## Error Handling

The tool uses `anyhow` for error handling. Errors are written to stderr with context:

```
Error: Failed to connect to PostgreSQL
Caused by: connection refused
```

Agents should:
1. Check exit codes (non-zero indicates failure)
2. Parse stderr for error details
3. Handle common errors (connection refused, already exists, etc.)

## Output Parsing

### Extracting Database/Table Lists

```bash
# Extract database names (one per line)
db ps ls | grep "^\s*-" | sed 's/^\s*-\s*//'

# Count databases
db ps ls | grep "Total:" | awk '{print $2}'
```

## Best Practices for Agents

1. **Use Configuration Files**: Pre-configure connection settings to avoid passing credentials repeatedly
2. **Check Existence First**: List before creating to avoid errors
3. **Handle Errors Gracefully**: Check exit codes and parse error messages
4. **Use Timeouts**: For network operations, implement timeouts
5. **Validate Inputs**: Sanitize database/table names before passing to the tool
6. **Log Operations**: Keep audit trails of database operations

## Example Agent Script

```bash
#!/bin/bash
set -euo pipefail

# Configuration
DB_HOST="${DB_HOST:-localhost}"
DB_USER="${DB_USER:-postgres}"
DB_NAME="myapp_prod"

# Check if database exists
if db ps ls --host "$DB_HOST" --user "$DB_USER" | grep -q "$DB_NAME"; then
    echo "Database $DB_NAME already exists"
else
    echo "Creating database $DB_NAME"
    db ps create "$DB_NAME" --host "$DB_HOST" --user "$DB_USER"
fi

# Verify creation
if db ps ls --host "$DB_HOST" --user "$DB_USER" | grep -q "$DB_NAME"; then
    echo "✓ Database $DB_NAME is ready"
    exit 0
else
    echo "✗ Failed to create database $DB_NAME"
    exit 1
fi
```

## Integration with CI/CD

### GitHub Actions Example

```yaml
- name: Create test database
  run: |
    db ps create test_db \
      --host localhost \
      --user postgres \
      --password ${{ secrets.DB_PASSWORD }}
```

### Docker Compose Integration

```yaml
services:
  app:
    depends_on:
      - db-setup
  db-setup:
    image: your-image-with-db-tool
    command: db ps create myapp
    environment:
      - PGPASSWORD=password
```

## Limitations

- Interactive commands (`config`) require TTY and are not suitable for non-interactive agent use
- Table creation always uses PK/SK schema - custom schemas not supported via CLI
- No update/delete operations - tool focuses on listing and creating

## Future Enhancements

Potential improvements for better agent integration:
- JSON output format (`--json` flag)
- Dry-run mode (`--dry-run`)
- Batch operations support
- Table schema customization
- Update/delete operations

