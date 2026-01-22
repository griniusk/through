# Logging Documentation

## Overview

The Through backend implements comprehensive structured logging using the `tracing` ecosystem with dual output:
- **Console output**: Human-readable logs to stdout
- **File output**: JSON-structured logs with daily rotation

## Configuration

### Log Levels

Set via the `RUST_LOG` environment variable:

```bash
# Default (info level)
RUST_LOG=info

# Debug level for all modules
RUST_LOG=debug

# Debug for specific modules
RUST_LOG=through_backend=debug,sqlx=warn

# Trace level (very verbose)
RUST_LOG=trace
```

### Log Files

- **Location**: `logs/through-backend.log`
- **Rotation**: Daily at midnight UTC
- **Format**: JSON (structured logging)
- **Retention**: Manual cleanup required

Example log file entry:
```json
{
  "timestamp": "2025-12-21T21:30:00.123456Z",
  "level": "INFO",
  "target": "through_backend::repo::blocks_repo",
  "fields": {
    "message": "Lens block created in draft state",
    "block_id": "550e8400-e29b-41d4-a716-446655440000"
  }
}
```

## Logging Levels by Layer

### Repository Layer (`repo/`)
- **DEBUG**: Database queries, fetches
- **INFO**: Create, update, delete operations
- **WARN**: Not found scenarios

**Example:**
```rust
tracing::info!(user_id = %user_id, duration_days, "Creating lens block");
```

### Services Layer (`services/`)
- **DEBUG**: Internal processing (LLM stub, summary generation)
- **INFO**: Major operations (scheduling notifications, generating summaries)

**Example:**
```rust
tracing::info!(
    block_id = %block_id,
    user_id = %user_id,
    starts_at = %starts_at,
    ends_at = %ends_at,
    "Scheduling block notifications"
);
```

### Routes Layer (`routes/`)
- **DEBUG**: GET requests, polling operations
- **INFO**: POST/PUT/DELETE operations, state changes

**Example:**
```rust
tracing::info!(block_id = %id, "POST /blocks/{id}/commit - Committing block to active state");
```

## Key Events Logged

### User Operations
- User creation
- User lookup (with not found warnings)

### Perspective & Narrative Flow
- Perspective input creation with text length
- Narrative option generation
- Stance generation

### Block Lifecycle
- Block creation (draft state)
- Stance addition
- Block commit (draft → active)
- Block end (active → ended)
- State transitions

### Reflections
- Reflection creation with kind (daily/end_of_block)
- Tested flag tracking

### Notifications
- Notification scheduling (count and time range)
- Notification processing (batch count)
- Notification cancellation
- Outbox polling

### Background Worker
- Worker startup
- Periodic notification processing
- Error handling

## Structured Fields

Common structured fields used throughout:

| Field | Type | Description |
|-------|------|-------------|
| `user_id` | UUID | User identifier |
| `block_id` | UUID | Lens block identifier |
| `perspective_id` | UUID | Perspective input identifier |
| `narrative_id` | UUID | Narrative option identifier |
| `duration_days` | i32 | Block duration |
| `state` | String | Block state |
| `kind` | String | Reflection or notification kind |
| `tested` | bool | Reflection tested flag |
| `stance_count` | usize | Number of stances |
| `text_length` | usize | Input text length |
| `processed_count` | usize | Notifications processed |

## Viewing Logs

### Console (Development)
```bash
cargo run
# or with specific log level
RUST_LOG=debug cargo run
```

### File Logs (Production)
```bash
# View latest logs
tail -f logs/through-backend.log

# Parse JSON logs with jq
tail -f logs/through-backend.log | jq .

# Filter by level
tail -f logs/through-backend.log | jq 'select(.level == "ERROR")'

# Filter by block_id
tail -f logs/through-backend.log | jq 'select(.fields.block_id == "550e8400-e29b-41d4-a716-446655440000")'

# Count logs by level
cat logs/through-backend.log | jq -r .level | sort | uniq -c
```

## Error Handling

Errors are automatically logged with context:

```rust
// Automatic error logging via AppError
return Err(AppError::NotFound); // Logs with context

// Database errors include SQL context
sqlx::query(...).await?; // Logs query on error
```

## Performance Considerations

- **Async logging**: File writes are non-blocking
- **Structured fields**: Use `%` for Display, `?` for Debug formatting
- **Conditional compilation**: Debug logs can be stripped in release builds

## Best Practices

1. **Use structured fields** instead of string interpolation:
   ```rust
   // Good
   tracing::info!(user_id = %id, "User created");
   
   // Avoid
   tracing::info!("User created: {}", id);
   ```

2. **Include context** in log messages:
   ```rust
   tracing::info!(block_id = %id, state = "active", "Block committed");
   ```

3. **Use appropriate levels**:
   - `ERROR`: Unrecoverable errors
   - `WARN`: Recoverable issues, not found
   - `INFO`: State changes, important operations
   - `DEBUG`: Detailed flow, queries
   - `TRACE`: Very verbose debugging

4. **Log at boundaries**: Entry/exit of major operations

5. **Avoid logging sensitive data**: Never log passwords, tokens, or PII

## Monitoring & Alerting

For production, consider:
- Log aggregation (ELK, Datadog, CloudWatch)
- Alert on ERROR level logs
- Monitor notification processing rate
- Track block state transitions
- Monitor database query performance

## Troubleshooting

### No logs appearing
- Check `RUST_LOG` environment variable
- Verify `logs/` directory exists and is writable
- Check file permissions

### Too many logs
- Increase log level: `RUST_LOG=warn` or `RUST_LOG=error`
- Filter specific modules: `RUST_LOG=through_backend=info,sqlx=warn`

### Log rotation not working
- Logs rotate at midnight UTC
- Check system time and timezone
- Verify disk space

## Example Log Flow

Complete block creation flow:

```
INFO  POST /perspectives - Creating perspective with narratives (user_id=..., text_length=20)
INFO  Creating perspective input (user_id=..., text_length=20, source=None)
INFO  Perspective input created (perspective_id=...)
DEBUG Generating narrative options (text_length=20)
DEBUG Creating narrative options (perspective_id=..., count=3)
INFO  POST /narratives/{id}/stances - Generating stances (narrative_id=...)
DEBUG Generating stances for narrative
INFO  POST /blocks - Creating draft block (user_id=..., narrative_id=..., duration=14)
INFO  Creating lens block (user_id=..., duration_days=14)
INFO  Lens block created in draft state (block_id=...)
INFO  POST /blocks/{id}/stances - Adding stances (block_id=..., stance_count=3)
INFO  Saving stances (block_id=..., stance_count=3)
INFO  POST /blocks/{id}/commit - Committing block to active state (block_id=...)
INFO  Updating block state (block_id=..., state=active)
INFO  Scheduling block notifications (block_id=..., user_id=..., starts_at=..., ends_at=...)
INFO  All notifications scheduled successfully (block_id=...)
```
