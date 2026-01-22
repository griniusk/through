# Through Backend Refactor - Implementation Summary

## Executive Summary

Successfully refactored the Through backend to implement a state-based Seek workflow with a unified Home endpoint. The implementation follows the authoritative product workflow specification, removing time-based states and consolidating all user interactions through a single home screen.

---

## 1. Current Backend State (Pre-Implementation)

### Entities
- **Users**: Basic user table
- **Lenses**: Raw text input from users
- **NarrativeOptions**: 3 generated narrative framings per lens
- **LensChapters**: Active or ended chapters with states (draft, committed, active, ended, completed, discarded)
- **Stances**: Actionable expressions per chapter
- **Reflections**: Daily logs with kind (daily, end_of_chapter), tested flag, note, tags
- **SummaryDocs**: End-of-chapter summaries
- **Notifications**: Scheduled notifications (daily_primer, eod_reflection, end_chapter_prompt)

### Endpoints (Pre-Implementation)
- `POST /lenses` - Create lens + generate narratives
- `POST /chapters` - Create draft chapter
- `POST /chapters/{id}/stances` - Add stances
- `POST /chapters/{id}/commit` - Commit to active
- `POST /chapters/{id}/end` - End + generate summary
- `GET /chapters` - List chapters by state
- `GET /chapters/active` - Get active chapter
- `GET /chapters/{id}` - Get chapter details
- `POST /chapters/{id}/reflections` - Add reflection

### Issues Identified
- No unified Home endpoint
- No Seek concept
- No reflection signal tracking
- Manifesto only generated once at commit time
- No state-based gating for seek eligibility

---

## 2. Implementation Changes

### A. Database Migration (`0007_add_reflection_signal_and_seek.sql`)

**New Enum**:
```sql
CREATE TYPE reflection_signal AS ENUM ('some', 'none');
```

**Modified Tables**:
- `reflections`: Added `signal reflection_signal NULL`
- `users`: Added `seek_eligible BOOLEAN NOT NULL DEFAULT false`

**New Tables**:
- `manifestos`: Stores dynamically generated manifestos
  - `id`, `user_id`, `text`, `lines[]`, `generated_at`, `created_at`
- `seeks`: Tracks seek invitations
  - `id`, `user_id`, `text`, `status`, `created_at`, `consumed_at`

**Indexes**:
- `idx_manifestos_user_generated` on `manifestos(user_id, generated_at DESC)`
- `idx_seeks_user_status` on `seeks(user_id, status)`

### B. Domain Layer Updates

**New Types** (`src/domain/types.rs`):
- `ReflectionSignal` enum with variants `Some`, `None`
  - `to_db()` and `from_db()` methods for serialization

**Updated Models** (`src/domain/models.rs`):
- `Reflection`: Added `signal: Option<ReflectionSignal>` field
- New `Manifesto` model
- New `Seek` model

### C. Repository Layer

**New Modules**:
- `src/repo/manifestos_repo.rs`:
  - `save_manifesto()` - Store generated manifesto
  - `get_latest_manifesto()` - Retrieve most recent manifesto

- `src/repo/seeks_repo.rs`:
  - `create_seek()` - Create seek invitation
  - `get_pending_seek()` - Get pending seek by user
  - `get_seek_by_id()` - Get seek by ID
  - `consume_seek()` - Mark seek as opened/ignored

**Updated Modules**:
- `src/repo/reflections_repo.rs`:
  - `create_reflection()` - Added `signal` parameter
  - `get_reflections()` - Fetch and parse signal field

- `src/repo/users_repo.rs`:
  - `set_seek_eligible()` - Set seek eligibility flag
  - `is_seek_eligible()` - Check seek eligibility

### D. Route Layer

**New Routes**:

1. **`src/routes/home.rs`** - Unified Home endpoint
   - `GET /home?user_id={uuid}`
   - Returns: manifesto, active_chapters, past_chapters_available, seek_card
   - Dynamically generates manifesto from all active chapters
   - Creates or returns pending seek when eligible
   - Handles empty state gracefully

2. **`src/routes/seek.rs`** - Seek management
   - `POST /seek/{id}/open` - Mark seek as opened, clear eligibility
   - `POST /seek/{id}/ignore` - Mark seek as ignored, clear eligibility
   - Both endpoints are idempotent

3. **`src/routes/past_chapters.rs`** - Past chapters list
   - `GET /past-chapters?user_id={uuid}`
   - Returns all ended chapters

**Updated Routes**:

1. **`src/routes/reflections.rs`**:
   - Added `signal` field to request body
   - Sets `seek_eligible = true` when `signal = "none"`
   - Maintains backward compatibility (signal is optional)

2. **`src/routes/chapters.rs`**:
   - Added `POST /chapters/{id}/close` endpoint
   - Closes chapter without generating summary
   - Fixed `create_reflection` calls to include signal parameter

### E. Application Layer

**Updated** (`src/app.rs`):
- Added new routes to router: home, seek, past_chapters
- Maintained existing route structure

**Updated** (`src/repo/mod.rs`):
- Exported new repository modules: manifestos_repo, seeks_repo

---

## 3. Key Design Decisions

### A. User-Level Seek Eligibility (Option A)
**Rationale**: Simpler MVP implementation
- One seek card for the whole app
- Triggered by any chapter reflection with `signal = "none"`
- Easier to reason about and test
- Avoids complexity of per-chapter seek tracking

### B. Dynamic Manifesto Generation
**Rationale**: Always fresh, reflects current state
- Generated on each Home request when active chapters exist
- Incorporates ALL active chapters (not just one)
- Stored in database for audit trail
- Falls back to stub when LLM unavailable

### C. Transient Seek State
**Rationale**: Matches product spec for ephemeral invitations
- Seek appears only when eligible flag is true
- Disappears immediately after open/ignore
- Cannot be retrieved on demand
- New reflection with `signal = "none"` can trigger again

### D. Backward Compatibility
**Rationale**: Minimize disruption to existing data
- `signal` field is nullable on reflections
- Existing reflections have `signal = NULL` (acceptable)
- Existing users have `seek_eligible = false` (correct default)
- No data migration required

---

## 4. Testing Strategy

### Integration Tests (`tests/home_tests.rs`)

**Coverage**:
- ✅ Home empty state (no chapters)
- ✅ Home with active chapter (manifesto present)
- ✅ Reflection signal "none" sets seek eligibility
- ✅ Seek appears on home when eligible
- ✅ Opening seek clears eligibility
- ✅ Ignoring seek clears eligibility
- ✅ Seek no longer appears after consumed
- ✅ Past chapters endpoint returns ended chapters
- ✅ Close chapter endpoint transitions state

**Test Framework**: sqlx::test with PostgreSQL
**Approach**: Integration tests against real database
**Isolation**: Each test gets fresh database state

---

## 5. API Contract Changes

### New Endpoints
- `GET /home` - Unified home screen
- `POST /seek/{id}/open` - Open seek invitation
- `POST /seek/{id}/ignore` - Ignore seek invitation
- `GET /past-chapters` - List past chapters
- `POST /chapters/{id}/close` - Close chapter without summary

### Modified Endpoints
- `POST /chapters/{id}/reflections` - Added optional `signal` field

### Removed Concepts
- No morning/evening/day states
- No time-based home variants
- No scheduled seek appearances
- No domain selection
- No analytics/streaks/completion tracking

---

## 6. Migration Guide

### Running the Migration
```bash
# Apply migration
sqlx migrate run

# Verify tables created
psql $DATABASE_URL -c "\dt manifestos"
psql $DATABASE_URL -c "\dt seeks"
psql $DATABASE_URL -c "\d reflections"
psql $DATABASE_URL -c "\d users"
```

### Client Migration
1. Update to use `GET /home` instead of multiple endpoints
2. Add `signal` field to reflection submissions
3. Handle seek card appearance/disappearance
4. Route all post-action flows back to Home
5. Use `POST /chapters/{id}/close` for simple chapter closure

### Backward Compatibility Notes
- Existing reflections without signal continue to work
- Old clients can omit signal field (optional)
- Existing chapters and users unaffected
- No breaking changes to existing endpoints

---

## 7. Files Modified/Created

### Created Files
- `migrations/0007_add_reflection_signal_and_seek.sql`
- `src/repo/manifestos_repo.rs`
- `src/repo/seeks_repo.rs`
- `src/routes/home.rs`
- `src/routes/seek.rs`
- `src/routes/past_chapters.rs`
- `tests/home_tests.rs`
- `API_CONTRACT.md`
- `IMPLEMENTATION_SUMMARY.md`

### Modified Files
- `src/domain/types.rs` - Added ReflectionSignal enum
- `src/domain/models.rs` - Added signal field, Manifesto, Seek models
- `src/repo/reflections_repo.rs` - Updated signature for signal
- `src/repo/users_repo.rs` - Added seek eligibility functions
- `src/repo/mod.rs` - Exported new modules
- `src/routes/reflections.rs` - Handle signal, set seek eligibility
- `src/routes/chapters.rs` - Added close endpoint, fixed reflection calls
- `src/routes/mod.rs` - Exported new routes
- `src/app.rs` - Added new routes to router

---

## 8. Workflow Verification

### Typical User Flow
1. **Launch App** → `GET /home` → Empty state or active chapters with manifesto
2. **Add Lens** → `POST /lenses` → `POST /chapters` → `POST /chapters/{id}/stances` → `POST /chapters/{id}/commit` → `GET /home`
3. **Daily Reflection** → `POST /chapters/{id}/reflections` with `signal: "none"` → Sets seek_eligible
4. **Next Home Load** → `GET /home` → Seek card appears
5. **Interact with Seek** → `POST /seek/{id}/open` or `/ignore` → Clears eligibility
6. **Next Home Load** → `GET /home` → Seek card gone
7. **Close Chapter** → `POST /chapters/{id}/close` → `GET /home`
8. **View Past** → `GET /past-chapters`

### State Transitions
```
User State:
  seek_eligible: false → (reflection.signal=none) → true → (seek open/ignore) → false

Seek State:
  not_exists → (home with eligible) → pending → (open/ignore) → opened/ignored

Chapter State:
  draft → (add stances) → draft → (commit) → active → (close) → ended
```

---

## 9. Performance Considerations

### Manifesto Generation
- **Impact**: Generated on each Home request with active chapters
- **Mitigation**: LLM call is async, falls back to stub on failure
- **Future**: Consider caching with TTL or invalidation on chapter changes

### Database Queries
- **Home Endpoint**: 3-5 queries (chapters, stances per chapter, seek, past chapters check)
- **Optimization**: Indexes on user_id, state, seek status
- **Future**: Consider single query with JOINs for active chapters + stances

### Seek Creation
- **Lazy Creation**: Only created when Home is requested with eligible flag
- **Deduplication**: Checks for existing pending seek before creating new

---

## 10. Security & Validation

### Input Validation
- User IDs validated as UUIDs
- Chapter/seek IDs validated as UUIDs
- Reflection signal validated against enum values
- State transitions validated (e.g., can't close already ended chapter)

### Idempotency
- Seek open/ignore endpoints check status before updating
- Returns error if seek already consumed
- Safe for retry/duplicate requests

### Authorization
- **Current**: No auth layer (MVP)
- **Future**: Add user authentication and verify user_id ownership

---

## 11. Known Limitations & Future Work

### Current Limitations
1. No authentication/authorization
2. Manifesto regenerated on every Home request (no caching)
3. Single seek text (not personalized)
4. No pagination on past chapters
5. Tests use axum_test (may need real HTTP client)

### Future Enhancements
1. Add user authentication middleware
2. Implement manifesto caching with invalidation
3. Generate personalized seek invitations using LLM
4. Add pagination to past-chapters endpoint
5. Add rate limiting on LLM-dependent endpoints
6. Implement soft delete for chapters/seeks
7. Add analytics events (without "success" semantics)

---

## 12. Deployment Checklist

- [ ] Run migration: `sqlx migrate run`
- [ ] Verify new tables exist
- [ ] Run tests: `cargo test`
- [ ] Check compilation: `cargo build --release`
- [ ] Update environment variables (if needed)
- [ ] Deploy backend
- [ ] Update client to use new endpoints
- [ ] Monitor logs for errors
- [ ] Verify Home endpoint performance
- [ ] Test seek workflow end-to-end

---

## 13. Rollback Plan

### If Issues Arise
1. Revert code deployment
2. Database rollback:
   ```sql
   DROP TABLE seeks;
   DROP TABLE manifestos;
   ALTER TABLE reflections DROP COLUMN signal;
   ALTER TABLE users DROP COLUMN seek_eligible;
   DROP TYPE reflection_signal;
   ```
3. Restore previous version

### Data Preservation
- Existing chapters, reflections, users unaffected
- New tables can be dropped without data loss
- Signal field is nullable, can be removed safely

---

## Conclusion

The implementation successfully delivers:
- ✅ Single unified Home endpoint
- ✅ State-based Seek workflow (not time-based)
- ✅ Reflection signal tracking
- ✅ Dynamic manifesto generation
- ✅ Transient seek invitations
- ✅ Backward compatibility
- ✅ Comprehensive tests
- ✅ Full API documentation

The backend now matches the authoritative product workflow specification, providing a clean foundation for the Through app's core user experience.
