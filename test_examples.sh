#!/bin/bash

# MCP Server HTTP Test Examples
# This script demonstrates how to test the MCP server via HTTP requests

# Colors for output
GREEN='\033[0;32m'
BLUE='\033[0;34m'
NC='\033[0m' # No Color

# Server URL (default to localhost:3000)
SERVER_URL="${SERVER_URL:-http://localhost:3000}"

echo -e "${BLUE}=== MCP Server HTTP Test Examples ===${NC}\n"
echo "Server URL: $SERVER_URL"
echo ""

# Function to send HTTP POST request
send_request() {
    local request="$1"
    local description="$2"
    
    echo -e "${GREEN}Testing: $description${NC}"
    echo "Request: $request"
    echo "---"
    
    curl -s -X POST "$SERVER_URL" \
        -H "Content-Type: application/json" \
        -d "$request" | jq . 2>/dev/null || curl -s -X POST "$SERVER_URL" \
        -H "Content-Type: application/json" \
        -d "$request"
    echo -e "\n"
}

# Wait for server to be ready
echo "Checking server health..."
if curl -s -f "$SERVER_URL/health" > /dev/null; then
    echo "Server is ready!"
else
    echo "Warning: Server may not be running. Start it with: cargo run --release"
    echo ""
fi

# Test 1: Health Check
echo -e "${GREEN}Health Check${NC}"
curl -s "$SERVER_URL/health" | jq . 2>/dev/null || curl -s "$SERVER_URL/health"
echo -e "\n"

# Test 2: Initialize
send_request '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{}}' "Initialize Server"

# Test 3: List Tools
send_request '{"jsonrpc":"2.0","id":2,"method":"tools/list","params":{}}' "List Available Tools"

# Test 4: Get ETH Balance
send_request '{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"get_balance","arguments":{"address":"0xd8dA6BF26964aF9D7eEd9e03E53415D37aA96045"}}}' "Get ETH Balance"

# Test 5: Get ERC20 Token Balance (USDC)
send_request '{"jsonrpc":"2.0","id":4,"method":"tools/call","params":{"name":"get_balance","arguments":{"address":"0xd8dA6BF26964aF9D7eEd9e03E53415D37aA96045","token_address":"0xA0b86991c6218b36c1d19D4a2e9Eb0cE3606eB48"}}}' "Get USDC Balance"

# Test 6: Get Token Price by Symbol
send_request '{"jsonrpc":"2.0","id":5,"method":"tools/call","params":{"name":"get_token_price","arguments":{"token_symbol":"USDC"}}}' "Get Token Price by Symbol"

# Test 7: Get Token Price by Address
send_request '{"jsonrpc":"2.0","id":6,"method":"tools/call","params":{"name":"get_token_price","arguments":{"token_address":"0xA0b86991c6218b36c1d19D4a2e9Eb0cE3606eB48"}}}' "Get Token Price by Address"

# Test 8: Simulate Token Swap
send_request '{"jsonrpc":"2.0","id":7,"method":"tools/call","params":{"name":"swap_tokens","arguments":{"from_token":"0xA0b86991c6218b36c1d19D4a2e9Eb0cE3606eB48","to_token":"0xdAC17F958D2ee523a2206206994597C13D831ec7","amount":"100.0","slippage_tolerance":0.5}}}' "Simulate Token Swap (USDC to USDT)"

echo -e "${BLUE}=== Tests Complete ===${NC}"
