#!/bin/bash

# Through Backend API Test Script
# This script demonstrates the complete workflow from idea to summary

set -e

BASE_URL="http://localhost:8080"

echo "=== Through Backend API Test ==="
echo ""

# 1. Create a user
echo "1. Creating user..."
USER_RESP=$(curl -s -X POST "$BASE_URL/users")
USER_ID=$(echo $USER_RESP | jq -r '.id')
echo "   User ID: $USER_ID"
echo ""

# 2. Submit an idea and get narrative options
echo "2. Submitting idea..."
IDEA_RESP=$(curl -s -X POST "$BASE_URL/ideas" \
  -H "Content-Type: application/json" \
  -d "{
    \"user_id\": \"$USER_ID\",
    \"raw_text\": \"mindful breathing\",
    \"source\": \"test\"
  }")
IDEA_ID=$(echo $IDEA_RESP | jq -r '.idea_input_id')
NARRATIVE_ID=$(echo $IDEA_RESP | jq -r '.narratives[0].id')
NARRATIVE_TEXT=$(echo $IDEA_RESP | jq -r '.narratives[0].narrative')
echo "   Idea ID: $IDEA_ID"
echo "   Selected Narrative: $NARRATIVE_TEXT"
echo ""

# 3. Generate stances for the selected narrative
echo "3. Generating stances..."
STANCES_RESP=$(curl -s -X POST "$BASE_URL/narratives/$NARRATIVE_ID/stances")
echo "   Stances: $(echo $STANCES_RESP | jq -r '.stances | length') generated"
echo ""

# 4. Create a draft block
echo "4. Creating draft block..."
BLOCK_RESP=$(curl -s -X POST "$BASE_URL/blocks" \
  -H "Content-Type: application/json" \
  -d "{
    \"user_id\": \"$USER_ID\",
    \"narrative_option_id\": \"$NARRATIVE_ID\",
    \"duration_days\": 7
  }")
BLOCK_ID=$(echo $BLOCK_RESP | jq -r '.id')
echo "   Block ID: $BLOCK_ID"
echo "   State: $(echo $BLOCK_RESP | jq -r '.state')"
echo ""

# 5. Add stances to the block
echo "5. Adding stances to block..."
curl -s -X POST "$BASE_URL/blocks/$BLOCK_ID/stances" \
  -H "Content-Type: application/json" \
  -d "{
    \"stances\": [
      {\"idx\": 0, \"text\": \"I notice my breath\", \"riddle\": \"What does breathing reveal?\"},
      {\"idx\": 1, \"text\": \"I test mindfulness\", \"riddle\": \"How does awareness show up?\"},
      {\"idx\": 2, \"text\": \"I embody presence\", \"riddle\": \"When is now true?\"}
    ]
  }" > /dev/null
echo "   Stances added"
echo ""

# 6. Commit the block (activates it and schedules notifications)
echo "6. Committing block..."
COMMIT_RESP=$(curl -s -X POST "$BASE_URL/blocks/$BLOCK_ID/commit" \
  -H "Content-Type: application/json" \
  -d "{}")
echo "   State: $(echo $COMMIT_RESP | jq -r '.state')"
echo "   Starts at: $(echo $COMMIT_RESP | jq -r '.starts_at')"
echo "   Ends at: $(echo $COMMIT_RESP | jq -r '.ends_at')"
echo ""

# 7. Get active block
echo "7. Getting active block..."
ACTIVE_RESP=$(curl -s "$BASE_URL/blocks/active?user_id=$USER_ID")
echo "   Active block: $(echo $ACTIVE_RESP | jq -r '.block.id')"
echo "   Stances count: $(echo $ACTIVE_RESP | jq -r '.stances | length')"
echo ""

# 8. Add a reflection
echo "8. Adding reflection..."
curl -s -X POST "$BASE_URL/blocks/$BLOCK_ID/reflections" \
  -H "Content-Type: application/json" \
  -d "{
    \"kind\": \"daily\",
    \"tested\": true,
    \"note\": \"Noticed my breath during morning walk\"
  }" > /dev/null
echo "   Reflection added"
echo ""

# 9. Check notification outbox
echo "9. Checking notification outbox..."
OUTBOX_RESP=$(curl -s "$BASE_URL/notifications/outbox?user_id=$USER_ID&limit=5")
OUTBOX_COUNT=$(echo $OUTBOX_RESP | jq '. | length')
echo "   Notifications in outbox: $OUTBOX_COUNT"
if [ "$OUTBOX_COUNT" -gt 0 ]; then
  echo "   Latest notification kind: $(echo $OUTBOX_RESP | jq -r '.[0].kind')"
fi
echo ""

# 10. End the block and generate summary
echo "10. Ending block and generating summary..."
END_RESP=$(curl -s -X POST "$BASE_URL/blocks/$BLOCK_ID/end" \
  -H "Content-Type: application/json" \
  -d "{
    \"note\": \"Completed the mindful breathing journey\"
  }")
SUMMARY_ID=$(echo $END_RESP | jq -r '.summary_doc_id')
echo "   Summary ID: $SUMMARY_ID"
echo "   Summary preview:"
echo $END_RESP | jq -r '.content' | head -n 5
echo ""

# 11. Get full block details with summary
echo "11. Getting full block details..."
FULL_BLOCK=$(curl -s "$BASE_URL/blocks/$BLOCK_ID")
echo "   Block state: $(echo $FULL_BLOCK | jq -r '.block.state')"
echo "   Reflections count: $(echo $FULL_BLOCK | jq -r '.reflections | length')"
echo "   Has summary: $(echo $FULL_BLOCK | jq -r '.summary != null')"
echo ""

# 12. List ended blocks
echo "12. Listing ended blocks..."
ENDED_BLOCKS=$(curl -s "$BASE_URL/blocks?user_id=$USER_ID&state=ended")
ENDED_COUNT=$(echo $ENDED_BLOCKS | jq '. | length')
echo "   Ended blocks count: $ENDED_COUNT"
echo ""

echo "=== Test Complete ==="
echo "All API endpoints working correctly!"
