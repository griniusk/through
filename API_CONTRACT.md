# Through API Contract

## Overview
This document describes the final API contract for the Through backend after implementing user authentication and the state-based Seek workflow.

---

## Authentication

All endpoints except `/health`, `/auth/signup`, and `/auth/login` require authentication via JWT bearer token in the `Authorization` header.

**Header Format**:
```
Authorization: Bearer <access_token>
```

### POST /auth/signup
**Description**: Register a new user with email and password.

**Request Body**:
```json
{
  "email": "user@example.com",
  "password": "password123"
}
```

**Response** (200 OK):
```json
{
  "access_token": "jwt_access_token",
  "refresh_token": "jwt_refresh_token",
  "user": {
    "id": "uuid",
    "email": "user@example.com",
    "created_at": "ISO8601 timestamp"
  }
}
```

**Constraints**:
- Email must be valid format
- Password must be at least 8 characters
- Email must be unique (returns 400 if already exists)

---

### POST /auth/login
**Description**: Authenticate with email and password.

**Request Body**:
```json
{
  "email": "user@example.com",
  "password": "password123"
}
```

**Response** (200 OK):
```json
{
  "access_token": "jwt_access_token",
  "refresh_token": "jwt_refresh_token",
  "user": {
    "id": "uuid",
    "email": "user@example.com",
    "created_at": "ISO8601 timestamp"
  }
}
```

**Errors**:
- 401 Unauthorized: Invalid credentials

---

### POST /auth/refresh
**Description**: Exchange refresh token for a new access token.

**Request Body**:
```json
{
  "refresh_token": "jwt_refresh_token"
}
```

**Response** (200 OK):
```json
{
  "access_token": "new_jwt_access_token"
}
```

**Errors**:
- 401 Unauthorized: Invalid, expired, or revoked refresh token

---

### POST /auth/logout
**Description**: Revoke a refresh token (requires authentication).

**Headers**:
```
Authorization: Bearer <access_token>
```

**Request Body**:
```json
{
  "refresh_token": "jwt_refresh_token"
}
```

**Response** (200 OK):
```json
{
  "ok": true
}
```

---

### GET /auth/me
**Description**: Get current authenticated user information.

**Headers**:
```
Authorization: Bearer <access_token>
```

**Response** (200 OK):
```json
{
  "id": "uuid",
  "email": "user@example.com",
  "created_at": "ISO8601 timestamp"
}
```

**Errors**:
- 401 Unauthorized: Missing or invalid token

---

## Core Endpoints

### GET /home
**Description**: Single unified home screen endpoint that returns current manifesto, active chapters, seek card (if eligible), and past chapters availability.

**Authentication**: Required (Bearer token)

**Response**:
```json
{
  "manifesto": {
    "text": "Full manifesto text (80-140 words)",
    "lines": ["Short line 1", "Short line 2", "..."]
  } | null,
  "active_chapters": [
    {
      "id": "uuid",
      "narrative": "Chapter narrative text",
      "stances": ["Stance 1", "Stance 2", "..."],
      "created_at": "ISO8601 timestamp"
    }
  ],
  "past_chapters_available": true | false,
  "seek_card": {
    "id": "uuid",
    "text": "Seek invitation text"
  } | null
}
```

**Behavior**:
- `manifesto` is `null` when no active chapters exist
- `manifesto` is dynamically generated from all active chapters when present
- `active_chapters` is empty array when user has no active chapters
- `seek_card` is `null` unless `seek_eligible` flag is true
- When `seek_eligible` is true, creates or returns existing pending seek
- `past_chapters_available` is true if user has any ended chapters

---

### POST /lenses
**Description**: Create a new lens from user input and generate 3 narrative options.

**Authentication**: Required (Bearer token)

**Request Body**:
```json
{
  "raw_text": "User's lens input text",
  "source": "optional source identifier"
}
```

**Response**:
```json
{
  "lens_id": "uuid",
  "narratives": [
    {
      "id": "uuid",
      "idx": 0,
      "title": null,
      "narrative": "Generated narrative text",
      "tone_tags": null,
      "guardrails": null
    }
  ],
  "llm_used": true | false
}
```

---

### POST /chapters
**Description**: Create a draft chapter from a selected narrative option.

**Authentication**: Required (Bearer token)

**Request Body**:
```json
{
  "narrative_option_id": "uuid",
  "duration_days": 14
}
```

**Response**:
```json
{
  "id": "uuid",
  "user_id": "uuid",
  "narrative": "Narrative text",
  "duration_days": 14,
  "state": "draft",
  "committed_at": null,
  "starts_at": null,
  "ends_at": null
}
```

**Constraints**:
- `duration_days` must be 1-365

---

### POST /chapters/{id}/stances
**Description**: Add stances to a draft chapter.

**Request Body**:
```json
{
  "stances": [
    {
      "idx": 0,
      "text": "Stance text",
      "riddle": "Optional riddle text"
    }
  ]
}
```

**Response**:
```json
{
  "ok": true
}
```

**Constraints**:
- Chapter must be in `draft` state
- 1-10 stances allowed

---

### POST /chapters/{id}/commit
**Description**: Commit a draft chapter to active state. Ends any existing active chapter, schedules notifications, and generates manifesto.

**Request Body**:
```json
{
  "starts_at": "ISO8601 timestamp (optional, defaults to now)"
}
```

**Response**:
```json
{
  "id": "uuid",
  "user_id": "uuid",
  "narrative": "Narrative text",
  "duration_days": 14,
  "state": "active",
  "committed_at": "ISO8601 timestamp",
  "starts_at": "ISO8601 timestamp",
  "ends_at": "ISO8601 timestamp"
}
```

**Behavior**:
- Automatically ends any existing active chapter
- Cancels notifications for previous active chapter
- Schedules new notifications (daily primer, EOD reflection, end chapter prompt)
- Generates manifesto and stores in notifications payload

---

### POST /chapters/{id}/reflections
**Description**: Add a reflection to a chapter. If signal is "none", sets seek_eligible flag.

**Request Body**:
```json
{
  "kind": "daily" | "end_of_chapter",
  "tested": true | false,
  "note": "Optional reflection note",
  "signal": "some" | "none" (optional)
}
```

**Response**:
```json
{
  "ok": true
}
```

**Behavior**:
- When `signal` is `"none"`, sets `users.seek_eligible = true`
- Signal is optional for backward compatibility
- UI wording stays soft; backend stores enum

---

### POST /chapters/{id}/close
**Description**: Close an active chapter without generating a summary. Simple state transition to ended.

**Response**:
```json
{
  "ok": true
}
```

**Behavior**:
- Sets chapter state to `ended`
- Cancels pending notifications
- Does NOT generate summary (unlike `/chapters/{id}/end`)

---

### POST /chapters/{id}/end
**Description**: End a chapter and generate a summary document.

**Request Body**:
```json
{
  "note": "Optional end-of-chapter reflection note"
}
```

**Response**:
```json
{
  "summary_doc_id": "uuid",
  "content": "Generated summary markdown"
}
```

**Behavior**:
- Sets chapter state to `ended`
- Cancels pending notifications
- Generates and saves summary document
- Optionally creates end-of-chapter reflection with note

---

### GET /past-chapters
**Description**: Retrieve all ended chapters for the authenticated user.

**Authentication**: Required (Bearer token)

**Response**:
```json
[
  {
    "id": "uuid",
    "narrative": "Chapter narrative",
    "duration_days": 14,
    "started_at": "ISO8601 timestamp" | null,
    "ended_at": "ISO8601 timestamp" | null,
    "created_at": "ISO8601 timestamp"
  }
]
```

---

### POST /seek/{id}/open
**Description**: Mark a seek invitation as opened and clear seek eligibility.

**Response**:
```json
{
  "ok": true
}
```

**Behavior**:
- Sets seek status to `"opened"`
- Sets `users.seek_eligible = false`
- Sets `consumed_at` timestamp
- Idempotent: returns error if seek already consumed

---

### POST /seek/{id}/ignore
**Description**: Mark a seek invitation as ignored and clear seek eligibility.

**Response**:
```json
{
  "ok": true
}
```

**Behavior**:
- Sets seek status to `"ignored"`
- Sets `users.seek_eligible = false`
- Sets `consumed_at` timestamp
- Idempotent: returns error if seek already consumed

---

## Seek Workflow

### State-Based Gating
- Seek is **NOT** visible by default on Home
- Seek becomes eligible when a reflection has `signal = "none"`
- Seek eligibility is a **user-level flag** (not chapter-level)
- When eligible, Home endpoint includes exactly ONE seek card
- Seek is transient: after opened OR ignored, it disappears (flag cleared)
- Seek is NOT reachable on demand (no dedicated "get seek" button)

### Lifecycle
1. User adds reflection with `signal = "none"` → `users.seek_eligible = true`
2. Next Home request creates or returns pending seek → `seek_card` appears
3. User opens or ignores seek → `users.seek_eligible = false`, seek status updated
4. Next Home request → `seek_card = null` (no longer appears)
5. Future reflection with `signal = "none"` can trigger eligibility again

---

## Data Model Changes

### New Tables

#### `refresh_sessions`
```sql
CREATE TABLE refresh_sessions (
    id UUID PRIMARY KEY,
    user_id UUID REFERENCES users(id),
    refresh_token_hash TEXT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL,
    expires_at TIMESTAMPTZ NOT NULL,
    revoked_at TIMESTAMPTZ NULL
);
```

#### `manifestos`
```sql
CREATE TABLE manifestos (
    id UUID PRIMARY KEY,
    user_id UUID REFERENCES users(id),
    text TEXT NOT NULL,
    lines TEXT[] NOT NULL,
    generated_at TIMESTAMPTZ NOT NULL,
    created_at TIMESTAMPTZ NOT NULL
);
```

#### `seeks`
```sql
CREATE TABLE seeks (
    id UUID PRIMARY KEY,
    user_id UUID REFERENCES users(id),
    text TEXT NOT NULL,
    status TEXT NOT NULL, -- 'pending', 'opened', 'ignored'
    created_at TIMESTAMPTZ NOT NULL,
    consumed_at TIMESTAMPTZ NULL
);
```

### Modified Tables

#### `users`
- Added: `email TEXT UNIQUE` (for authentication)
- Added: `password_hash TEXT` (Argon2 hashed passwords)
- Added: `seek_eligible BOOLEAN NOT NULL DEFAULT false`

#### `reflections`
- Added: `signal reflection_signal NULL` (enum: 'some', 'none')

### New Enums
```sql
CREATE TYPE reflection_signal AS ENUM ('some', 'none');
```

---

## Migration Path

### Migration File: `0008_add_user_authentication.sql`
- Adds `email` and `password_hash` columns to `users` table
- Creates `refresh_sessions` table for managing refresh tokens
- Adds necessary indexes for email lookups and session management

### Migration File: `0007_add_reflection_signal_and_seek.sql`
- Creates `reflection_signal` enum
- Adds `signal` column to `reflections` (nullable for backward compatibility)
- Adds `seek_eligible` flag to `users`
- Creates `manifestos` table
- Creates `seeks` table
- Adds necessary indexes

### Backward Compatibility
- Existing reflections have `signal = NULL` (acceptable)
- Existing users have `seek_eligible = false` (correct default)
- No data migration required

---

## Removed/Deprecated

### Time-Based States (REMOVED)
- No morning/evening/day states
- No time-of-day routing
- No scheduled seek appearances

### Multiple Home Variants (CONSOLIDATED)
- Single `/home` endpoint replaces any home variants
- All post-action flows return to Home

### Domain Selection (NOT IMPLEMENTED)
- No domains, schedules, or time-based triggers
- No analytics, completion tracking, or streaks
- No "success" semantics

---

## Testing Coverage

### Home Endpoint Tests
- ✅ Empty state (no chapters, no manifesto, no seek)
- ✅ Normal state (active chapters, manifesto present)
- ✅ Seek card appears when eligible
- ✅ Seek card disappears after consumed

### Reflection Signal Tests
- ✅ Signal "none" sets seek_eligible flag
- ✅ Signal "some" does not affect seek eligibility

### Seek Lifecycle Tests
- ✅ Opening seek clears eligibility
- ✅ Ignoring seek clears eligibility
- ✅ Seek no longer appears after consumed
- ✅ Cannot consume seek twice (idempotent)

### Chapter Management Tests
- ✅ Close endpoint transitions to ended state
- ✅ Past chapters endpoint returns ended chapters

---

## Implementation Notes

### Manifesto Generation
- Dynamically generated on each Home request when active chapters exist
- Uses LLM if configured, falls back to stub
- Stored in `manifestos` table with timestamp
- Incorporates ALL active chapters (not just one)

### Concurrency Safety
- Seek open/ignore endpoints are idempotent
- Multiple Home requests won't create duplicate seeks
- Chapter commit automatically handles existing active chapter

### Error Handling
- 404 for missing resources
- 400 for invalid state transitions
- Clear error messages for client debugging

---

## Client Integration Guide

### Authentication Flow
1. **New User** → POST `/auth/signup` → Store `access_token` and `refresh_token`
2. **Returning User** → POST `/auth/login` → Store `access_token` and `refresh_token`
3. **Token Expired** → POST `/auth/refresh` with `refresh_token` → Update `access_token`
4. **Logout** → POST `/auth/logout` with `refresh_token` → Clear stored tokens

### Typical Flow
1. **App Launch** → GET `/home` (with Bearer token)
2. **Add Lens** → POST `/lenses` → POST `/chapters` → POST `/chapters/{id}/stances` → POST `/chapters/{id}/commit` → GET `/home`
3. **Daily Reflection** → POST `/chapters/{id}/reflections` (with signal) → GET `/home`
4. **Seek Appears** → User sees seek card on Home
5. **Open/Ignore Seek** → POST `/seek/{id}/open` or `/seek/{id}/ignore` → GET `/home`
6. **Close Chapter** → POST `/chapters/{id}/close` → GET `/home`
7. **View Past** → GET `/past-chapters?user_id={id}`

### Key Principles
- All requests (except signup/login) require Bearer token authentication
- Store access and refresh tokens securely on the client
- Refresh access token when it expires (typically 1 hour)
- Always return to Home after actions
- Home is the source of truth for current state
- Seek is ephemeral and state-gated
- Manifesto is always fresh (regenerated)
- No client-side state management for seek eligibility
- User data is automatically scoped by JWT user_id

---

## Version
- API Version: 2.0 (with authentication)
- Migration Version: 0008
- Last Updated: 2026-01-23

## Security

### Password Storage
- Passwords are hashed using Argon2 (industry standard)
- Password hashes are never returned in API responses
- Minimum password length: 8 characters

### JWT Tokens
- Access tokens expire after 1 hour (configurable via `JWT_ACCESS_TOKEN_EXPIRY_SECS`)
- Refresh tokens expire after 30 days (configurable via `JWT_REFRESH_TOKEN_EXPIRY_SECS`)
- Refresh tokens are stored as hashes in the database
- Tokens can be revoked via logout endpoint

### Authorization
- All user data is automatically scoped to the authenticated user
- Users cannot access other users' data
- 404 errors are returned for unauthorized resource access (prevents information leakage)
