# Command Line Testing Examples

This document provides practical examples for testing the MCP server via HTTP API.

## Prerequisites

1. Start the server:
```bash
cargo run --release
```

The server will start on `http://localhost:3000` by default.

2. Verify server is running:
```bash
curl http://localhost:3000/health
```

Expected response:
```json
{
  "status": "ok",
  "service": "ethereum-trading-mcp-server"
}
```

## Examples

### 1. Initialize Server

```bash
curl -X POST http://localhost:3000 \
  -H "Content-Type: application/json" \
  -d '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{}}'
```

**Expected Response:**
```json
{
  "jsonrpc": "2.0",
  "id": 1,
  "result": {
    "protocolVersion": "2024-11-05",
    "capabilities": {...},
    "serverInfo": {...}
  }
}
```

### 2. List Available Tools

```bash
curl -X POST http://localhost:3000 \
  -H "Content-Type: application/json" \
  -d '{"jsonrpc":"2.0","id":2,"method":"tools/list","params":{}}'
```

### 3. Get ETH Balance

```bash
# Simple format
curl -X POST http://localhost:3000 \
  -H "Content-Type: application/json" \
  -d '{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"get_balance","arguments":{"address":"0xd8dA6BF26964aF9D7eEd9e03E53415D37aA96045"}}}'

# Pretty formatted (with jq)
curl -X POST http://localhost:3000 \
  -H "Content-Type: application/json" \
  -d '{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"get_balance","arguments":{"address":"0xd8dA6BF26964aF9D7eEd9e03E53415D37aA96045"}}}' | jq .
```

**Multi-line format:**
```bash
curl -X POST http://localhost:3000 \
  -H "Content-Type: application/json" \
  -d '{
    "jsonrpc": "2.0",
    "id": 3,
    "method": "tools/call",
    "params": {
      "name": "get_balance",
      "arguments": {
        "address": "0xd8dA6BF26964aF9D7eEd9e03E53415D37aA96045"
      }
    }
  }'
```

### 4. Get ERC20 Token Balance (USDC)

```bash
curl -X POST http://localhost:3000 \
  -H "Content-Type: application/json" \
  -d '{"jsonrpc":"2.0","id":4,"method":"tools/call","params":{"name":"get_balance","arguments":{"address":"0xd8dA6BF26964aF9D7eEd9e03E53415D37aA96045","token_address":"0xA0b86991c6218b36c1d19D4a2e9Eb0cE3606eB48"}}}'
```

### 5. Get Token Price by Symbol

```bash
curl -X POST http://localhost:3000 \
  -H "Content-Type: application/json" \
  -d '{"jsonrpc":"2.0","id":5,"method":"tools/call","params":{"name":"get_token_price","arguments":{"token_symbol":"USDC"}}}'
```

### 6. Get Token Price by Address

```bash
curl -X POST http://localhost:3000 \
  -H "Content-Type: application/json" \
  -d '{"jsonrpc":"2.0","id":6,"method":"tools/call","params":{"name":"get_token_price","arguments":{"token_address":"0xA0b86991c6218b36c1d19D4a2e9Eb0cE3606eB48"}}}'
```

### 7. Simulate Token Swap

```bash
curl -X POST http://localhost:3000 \
  -H "Content-Type: application/json" \
  -d '{"jsonrpc":"2.0","id":7,"method":"tools/call","params":{"name":"swap_tokens","arguments":{"from_token":"0xA0b86991c6218b36c1d19D4a2e9Eb0cE3606eB48","to_token":"0xdAC17F958D2ee523a2206206994597C13D831ec7","amount":"100.0","slippage_tolerance":0.5}}}'
```

## Using Test Scripts

### Run All Examples

```bash
# Make sure server is running first
cargo run --release &

# Wait a moment for server to start
sleep 2

# Run tests
./test_examples.sh
```

### Test a Single Tool

```bash
# Test get_balance
./test_single.sh get_balance '{"address":"0xd8dA6BF26964aF9D7eEd9e03E53415D37aA96045"}'

# Test get_token_price
./test_single.sh get_token_price '{"token_symbol":"USDC"}'

# Test swap_tokens
./test_single.sh swap_tokens '{"from_token":"0xA0b86991c6218b36c1d19D4a2e9Eb0cE3606eB48","to_token":"0xdAC17F958D2ee523a2206206994597C13D831ec7","amount":"100.0","slippage_tolerance":0.5}'

# Specify custom server URL
./test_single.sh get_balance '{"address":"0xd8dA6BF26964aF9D7eEd9e03E53415D37aA96045"}' 'http://localhost:8080'
```

## Using Different HTTP Clients

### httpie

```bash
# Install: pip install httpie

http POST localhost:3000 \
  jsonrpc=2.0 \
  id:=1 \
  method=tools/call \
  params:='{"name":"get_balance","arguments":{"address":"0xd8dA6BF26964aF9D7eEd9e03E53415D37aA96045"}}'
```

### wget

```bash
wget --post-data='{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"get_balance","arguments":{"address":"0xd8dA6BF26964aF9D7eEd9e03E53415D37aA96045"}}}' \
  --header='Content-Type: application/json' \
  -O- \
  http://localhost:3000
```

## Common Token Addresses

For easy testing, here are some common token addresses:

- **WETH**: `0xC02aaA39b223FE8D0A0e5C4F27eAD9083C756Cc2`
- **USDC**: `0xA0b86991c6218b36c1d19D4a2e9Eb0cE3606eB48`
- **USDT**: `0xdAC17F958D2ee523a2206206994597C13D831ec7`
- **DAI**: `0x6B175474E89094C44Da98b954EedeAC495271d0F`
- **WBTC**: `0x2260FAC5E5542a773Aa44fBCfeDf7C193bc2C599`
- **UNI**: `0x1f9840a85d5aF5bf1D1762F925BDADdC4201F984`

## Example Output

When you run a get_balance command, you should see output like:

```json
{
  "jsonrpc": "2.0",
  "id": 3,
  "result": {
    "content": [
      {
        "type": "text",
        "text": "{\"address\":\"0xd8da6bf26964af9d7eed9e03e53415d37aa96045\",\"eth_balance\":1234.567890123456789012,\"token_balance\":null,\"token_address\":null,\"token_symbol\":null,\"token_decimals\":null}"
      }
    ]
  }
}
```

To extract just the actual data:
```bash
curl -X POST http://localhost:3000 \
  -H "Content-Type: application/json" \
  -d '{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"get_balance","arguments":{"address":"0xd8dA6BF26964aF9D7eEd9e03E53415D37aA96045"}}}' \
  | jq -r '.result.content[0].text' | jq .
```

## Changing Server Port

To run the server on a different port:

```bash
# Set PORT environment variable
PORT=8080 cargo run --release

# Then use the new port in requests
curl -X POST http://localhost:8080 \
  -H "Content-Type: application/json" \
  -d '{"jsonrpc":"2.0","id":1,"method":"tools/list","params":{}}'
```

## Troubleshooting

### Server doesn't respond

- Make sure the server is running: `cargo run --release`
- Check that the server is listening on the correct port
- Verify the health endpoint: `curl http://localhost:3000/health`

### Connection refused

- Ensure the server is started before running tests
- Check if another process is using port 3000
- Try a different port: `PORT=8080 cargo run --release`

### Invalid JSON errors

- Make sure to escape quotes properly in bash
- Use single quotes for the outer string and escape inner quotes
- Or use a file for complex JSON:
```bash
cat > request.json <<EOF
{
  "jsonrpc": "2.0",
  "id": 1,
  "method": "tools/call",
  "params": {
    "name": "get_balance",
    "arguments": {
      "address": "0xd8dA6BF26964aF9D7eEd9e03E53415D37aA96045"
    }
  }
}
EOF

curl -X POST http://localhost:3000 \
  -H "Content-Type: application/json" \
  -d @request.json
```

### Network timeout errors

- The default RPC endpoint may be rate-limited
- Consider using your own Infura/Alchemy endpoint in `.env`
- Check your internet connection
