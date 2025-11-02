#!/bin/bash

# Test a single MCP tool via HTTP
# Usage: ./test_single.sh <tool_name> [arguments_json] [server_url]
# Example: ./test_single.sh get_balance '{"address":"0xd8dA6BF26964aF9D7eEd9e03E53415D37aA96045"}'

if [ $# -lt 1 ]; then
    echo "Usage: $0 <tool_name> [arguments_json] [server_url]"
    echo ""
    echo "Examples:"
    echo "  $0 get_balance '{\"address\":\"0xd8dA6BF26964aF9D7eEd9e03E53415D37aA96045\"}'"
    echo "  $0 get_token_price '{\"token_symbol\":\"USDC\"}'"
    echo "  $0 swap_tokens '{\"from_token\":\"0xA0b86991c6218b36c1d19D4a2e9Eb0cE3606eB48\",\"to_token\":\"0xdAC17F958D2ee523a2206206994597C13D831ec7\",\"amount\":\"100.0\"}'"
    echo ""
    echo "Server URL defaults to http://localhost:3000"
    exit 1
fi

TOOL_NAME=$1
ARGUMENTS=${2:-"{}"}
SERVER_URL=${3:-"http://localhost:3000"}

# Build the JSON-RPC request
REQUEST=$(cat <<EOF
{
  "jsonrpc": "2.0",
  "id": 1,
  "method": "tools/call",
  "params": {
    "name": "$TOOL_NAME",
    "arguments": $ARGUMENTS
  }
}
EOF
)

echo "Server: $SERVER_URL"
echo "Request:"
echo "$REQUEST" | jq . 2>/dev/null || echo "$REQUEST"
echo ""
echo "Response:"
RESPONSE=$(curl -s -X POST "$SERVER_URL" \
    -H "Content-Type: application/json" \
    -d "$REQUEST")
echo "$RESPONSE" | jq . 2>/dev/null || echo "$RESPONSE"
