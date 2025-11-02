# 快速测试指南

## 启动服务器

首先启动服务器（在一个终端窗口）：

```bash
cargo run --release
```

服务器将在 `http://localhost:3000` 启动。你会看到：
```
MCP Server starting on http://0.0.0.0:3000
Health check available at http://0.0.0.0:3000/health
```

## 最简单的测试方式

### 1. 测试 get_balance 接口

在另一个终端窗口中运行：

```bash
# 查询 ETH 余额
curl -X POST http://localhost:3000 \
  -H "Content-Type: application/json" \
  -d '{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"get_balance","arguments":{"address":"0xd8dA6BF26964aF9D7eEd9e03E53415D37aA96045"}}}'

# 查询 USDC 代币余额
curl -X POST http://localhost:3000 \
  -H "Content-Type: application/json" \
  -d '{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"get_balance","arguments":{"address":"0xd8dA6BF26964aF9D7eEd9e03E53415D37aA96045","token_address":"0xA0b86991c6218b36c1d19D4a2e9Eb0cE3606eB48"}}}'
```

### 2. 测试 get_token_price 接口

```bash
# 通过代币符号查询价格
curl -X POST http://localhost:3000 \
  -H "Content-Type: application/json" \
  -d '{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"get_token_price","arguments":{"token_symbol":"USDC"}}}'

# 通过代币地址查询价格
curl -X POST http://localhost:3000 \
  -H "Content-Type: application/json" \
  -d '{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"get_token_price","arguments":{"token_address":"0xA0b86991c6218b36c1d19D4a2e9Eb0cE3606eB48"}}}'
```

### 3. 测试 swap_tokens 接口

```bash
# 模拟 USDC 到 USDT 的交换
curl -X POST http://localhost:3000 \
  -H "Content-Type: application/json" \
  -d '{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"swap_tokens","arguments":{"from_token":"0xA0b86991c6218b36c1d19D4a2e9Eb0cE3606eB48","to_token":"0xdAC17F958D2ee523a2206206994597C13D831ec7","amount":"100.0","slippage_tolerance":0.5}}}'
```

## 使用测试脚本

### 运行所有测试示例

```bash
# 确保服务器正在运行，然后在另一个终端运行：
./test_examples.sh
```

### 测试单个工具

```bash
# 测试余额查询
./test_single.sh get_balance '{"address":"0xd8dA6BF26964aF9D7eEd9e03E53415D37aA96045"}'

# 测试价格查询
./test_single.sh get_token_price '{"token_symbol":"USDC"}'

# 测试交换模拟
./test_single.sh swap_tokens '{"from_token":"0xA0b86991c6218b36c1d19D4a2e9Eb0cE3606eB48","to_token":"0xdAC17F958D2ee523a2206206994597C13D831ec7","amount":"100.0"}'
```

## 健康检查

测试服务器是否正常运行：

```bash
curl http://localhost:3000/health
```

应该返回：
```json
{
  "status": "ok",
  "service": "ethereum-trading-mcp-server"
}
```

## 常见问题

1. **如果连接被拒绝**：确保服务器正在运行，检查是否在正确的端口
2. **如果服务器不响应**：检查 `.env` 文件中的 `ETH_RPC_URL` 是否正确
3. **如果网络错误**：确保有互联网连接，RPC 端点可访问
4. **如果想使用不同的端口**：
   ```bash
   # 启动服务器时指定端口
   PORT=8080 cargo run --release
   
   # 然后在请求中使用新端口
   curl -X POST http://localhost:8080 ...
   ```

## 更多信息

详细的使用说明请参考：
- `README.md` - 完整的文档
- `COMMAND_LINE_EXAMPLES.md` - 更多命令行示例
