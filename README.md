# Through Backend

MVP backend for "Through" - a lens-based reflection and journaling system.

## Features

- **Perspective Input & Narrative Generation**: Submit raw text perspectives and receive 3 AI-generated narrative options
- **Lens Block Management**: Create, commit, and manage lens blocks with custom durations
- **Stance System**: Define and track stances (perspectives) for each lens
- **Reflection Tracking**: Daily and end-of-block reflections with tested/untested markers
- **Automated Scheduling**: Background worker sends notifications for daily primers, evening reflections, and end-of-block prompts
- **Summary Generation**: Automatic summary document creation when blocks end
- **Notification Outbox**: Mobile-friendly polling endpoint for retrieving notifications

## Tech Stack

- **Rust 2021** with Axum web framework
- **PostgreSQL** with SQLx for type-safe queries
- **Tokio** async runtime
- **Tower-HTTP** for CORS and tracing middleware
- **OpenAI Integration** with Structured Outputs for narrative/stance/manifesto/summary generation
- **LLM Stub Fallback** when OpenAI is not configured

## Setup

### Prerequisites

- Rust 1.70+ (edition 2024)
- Docker & Docker Compose (for PostgreSQL)
- SQLx CLI: `cargo install sqlx-cli --no-default-features --features postgres`

### Installation

1. Clone the repository
2. Copy environment variables:
   ```bash
   cp .env.example .env
   ```

3. Start PostgreSQL:
   ```bash
   docker-compose up -d
   ```
 
4. Run migrations:
   ```bash
   sqlx migrate run
   ```

5. (Optional) Configure OpenAI:
   ```bash
   # Add your OpenAI API key to .env
   OPENAI_API_KEY=sk-...
   ```
   If not configured, the backend falls back to deterministic stub responses.

6. Build and run:
   ```bash
   cargo run
   ```

The server will start on `http://0.0.0.0:8080`

## OpenAI Configuration

The backend uses OpenAI for generating narratives, stances, manifestos, and summaries. Configuration is via environment variables:

| Variable | Default | Description |
|----------|---------|-------------|
| `OPENAI_API_KEY` | *(required for LLM)* | Your OpenAI API key |
| `OPENAI_BASE_URL` | `https://api.openai.com/v1` | OpenAI API base URL |
| `OPENAI_MODEL` | `gpt-4o` | Model to use |
| `OPENAI_TIMEOUT_SECS` | `30` | Request timeout |
| `OPENAI_MAX_RETRIES` | `3` | Max retry attempts |
| `OPENAI_REASONING_EFFORT` | *(none)* | Reasoning effort (low/medium/high) |
| `OPENAI_TEMPERATURE_NARRATIVES` | `0.7` | Temperature for narrative generation |
| `OPENAI_TEMPERATURE_STANCES` | `0.4` | Temperature for stance generation |
| `OPENAI_TEMPERATURE_MANIFESTO` | `0.5` | Temperature for manifesto generation |
| `OPENAI_TEMPERATURE_SUMMARY` | `0.3` | Temperature for summary generation |
| `LLM_HEALTH_ENABLED` | `false` | Enable `/llm/health` endpoint |

**Security Note:** Never commit your API key. The key is only used server-side.

## Database Migrations

Migrations are in the `migrations/` directory and run automatically via SQLx.

To create a new migration:
```bash
sqlx migrate add <migration_name>
```

## API Endpoints

### Health
- `GET /health` - Health check

### Users
- `POST /users` - Create a new user
- `GET /users/:id` - Get user by ID

### Perspectives & Narratives
- `POST /perspectives` - Submit perspective text, returns 3 narrative options
  ```json
  {
    "user_id": "uuid",
    "raw_text": "your perspective text",
    "source": "optional source"
  }
  ```
  Response:
  ```json
  {
    "perspective_id": "uuid",
    "narratives": [
      {"id": "uuid", "idx": 0, "narrative": "Through the lens of..."},
      {"id": "uuid", "idx": 1, "narrative": "Exploring..."},
      {"id": "uuid", "idx": 2, "narrative": "Living with awareness of..."}
    ]
  }
  ```

- `POST /narratives/:narrative_option_id/stances` - Generate stances for a narrative
  Response:
  ```json
  {
    "stances": [
      {"idx": 0, "text": "I notice...", "riddle": "What does... reveal?"},
      {"idx": 1, "text": "I test...", "riddle": "How does... show up?"},
      {"idx": 2, "text": "I embody...", "riddle": "When is... true?"}
    ]
  }
  ```

### Lens Blocks
- `POST /blocks` - Create a draft block
  ```json
  {
    "user_id": "uuid",
    "narrative_option_id": "uuid",
    "duration_days": 14
  }
  ```

- `POST /blocks/:id/stances` - Add stances to draft block
  ```json
  {
    "stances": [
      {"idx": 0, "text": "I notice...", "riddle": "What does... reveal?"},
      {"idx": 1, "text": "I test...", "riddle": null}
    ]
  }
  ```

- `POST /blocks/:id/commit` - Commit block (transitions to active, schedules notifications)
  ```json
  {
    "starts_at": "2024-01-01T00:00:00Z"  // optional, defaults to now
  }
  ```

- `POST /blocks/:id/end` - End a block early and generate summary
  ```json
  {
    "note": "optional final reflection note"
  }
  ```

- `GET /blocks/:id` - Get block with stances, reflections, and summary
- `GET /blocks?user_id=uuid&state=ended` - List blocks by state (draft/active/ended)
- `GET /blocks/active?user_id=uuid` - Get active block with stances

### Reflections
- `POST /blocks/:id/reflections` - Add a reflection
  ```json
  {
    "kind": "daily",  // or "end_of_block"
    "tested": true,
    "note": "optional reflection note"
  }
  ```

### Notifications
- `GET /notifications/outbox?user_id=uuid&limit=50` - Poll notification outbox
  Response:
  ```json
  [
    {
      "id": "uuid",
      "kind": "daily_primer",
      "payload": {
        "type": "primer",
        "manifesto": "You are on a journey...",
        "narrative": "Through the lens of...",
        "stances": ["I notice...", "I test..."]
      },
      "created_at": "2024-01-01T09:00:00Z"
    }
  ]
  ```

## Workflow

1. **User creates account**: `POST /users`
2. **Submit perspective**: `POST /perspectives` with raw text → receives 3 narrative options
3. **Generate stances**: `POST /narratives/:id/stances` for chosen narrative
4. **Create block**: `POST /blocks` with selected narrative_option_id
5. **Add stances**: `POST /blocks/:id/stances` with generated or custom stances
6. **Commit block**: `POST /blocks/:id/commit` → transitions to active, schedules notifications
7. **Background worker**: Runs every 60s, processes due notifications into outbox
8. **Mobile polls**: `GET /notifications/outbox?user_id=...` to retrieve notifications
9. **User reflects**: `POST /blocks/:id/reflections` during block period
10. **End block**: Automatically ends at `ends_at` or manually via `POST /blocks/:id/end`
11. **Summary generated**: Automatic summary document created from narrative + reflections

## Background Worker

A Tokio task runs every 60 seconds to:
1. Query notifications with `due_at <= now()` and `status = 'pending'`
2. Mark them as `sent`
3. Insert into `notification_outbox` table
4. Mobile apps poll the outbox endpoint

## LLM Stub Service

Located in `src/services/llm_stub.rs`, provides deterministic generation:
- **Narratives**: Generates 3 variations from input text
- **Stances**: Creates 3 stances with riddles from narrative
- **Summary**: Formats narrative + reflection data into markdown
- **Manifesto**: Single-paragraph journey description

To swap with real LLM: Replace functions in `llm_stub.rs` with API calls to your LLM provider.

## Development

Run with auto-reload:
```bash
cargo watch -x run
```

Run tests:
```bash
cargo test
```

Check compilation:
```bash
cargo check
```

Format code:
```bash
cargo fmt
```

## Scheduling Rules

When a block is committed:
- **Daily Primer**: 09:00 UTC every day during block period
- **EOD Reflection**: 20:30 UTC every day (except last day)
- **End Block Prompt**: 20:30 UTC on the last day

All times are UTC. Future enhancement: support user timezones.

## State Machine

Blocks follow this state flow:
- `draft` → `active` (via commit)
- `active` → `ended` (via end endpoint or automatic)

Only one active block per user is allowed. Committing a new block automatically ends the previous active block.

## Database Schema

See `migrations/` for full schema. Key tables:
- `users` - User accounts
- `perspective_inputs` - Raw perspective submissions
- `narrative_options` - Generated narrative choices
- `lens_blocks` - Lens blocks (draft/active/ended)
- `stances` - Perspectives for each block
- `reflections` - Daily and end-of-block reflections
- `notifications` - Scheduled notifications (source of truth)
- `notification_outbox` - Delivered notifications (mobile polling)
- `summary_docs` - Generated summaries

## License

MIT
