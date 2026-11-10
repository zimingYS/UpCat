# UpCat AI Service

升学猫 UpCat 的 AI 对话服务：FastAPI + LangGraph，**只产事件流，不写任何业务表**。

```
浏览器 → Rust /api/v1/ai/chat/stream → POST /internal/chat/stream → DeepSeek
                                          └─ POST /api/v1/internal/tools/rag（检索回调 Rust）
```

## 目录

| 文件 | 作用 |
|---|---|
| `app/config.py` | 环境变量（密钥只从环境读，不落代码） |
| `app/llm.py` | OpenAI 兼容的流式 Chat 客户端（错误分类受控，不透传上游报文） |
| `app/graph.py` | LangGraph：`router`（关键词意图）→ `retrieve_knowledge`（回调 Rust）→ `compose_prompt` |
| `app/prompts.py` | 系统提示词（引用标注、不编造条款、纯文本输出） |
| `app/main.py` | `/health`、`/internal/chat/stream`（SSE 帧：meta/node/citation/token/done/error） |
| `tests/test_graph.py` | 离线单测（不联网、不连库） |

## 环境变量

| 变量 | 默认值 | 说明 |
|---|---|---|
| `LLM_BASE_URL` | `https://api.deepseek.com/v1` | 任何 OpenAI 兼容网关都可以 |
| `LLM_API_KEY` / `DEEPSEEK_API_KEY` | 空 | 空时 `/internal/chat/stream` 直接回 `NOT_CONFIGURED` |
| `LLM_MODEL` | `deepseek-chat` | |
| `LLM_TIMEOUT_SECONDS` | `60` | 单次上游等待 |
| `LLM_MAX_TOKENS` | `1024` | |
| `RAG_URL` | `http://backend:8080/api/v1/internal/tools/rag` | Rust 内网检索 |
| `INTERNAL_TOKEN` | 空 | Rust ↔ Python 共用；空时不校验（仅开发） |
| `RAG_LIMIT` | `5` | 召回片段数 |
| `CHAT_HISTORY_LIMIT` | `8` | 回传给模型的历史条数 |

## 本地运行

```bash
cd project/ai-service
pip install -r requirements.txt
export DEEPSEEK_API_KEY=sk-xxx
uvicorn app.main:app --host 0.0.0.0 --port 8000
```

容器方式（推荐，与生产一致）：

```bash
docker build -f project/deploy/Dockerfile.ai -t campuslife-ai:0.1.0 project/ai-service
docker compose -f project/deploy/compose.yaml up -d ai
```

## 测试

```bash
python -m unittest discover -s tests -v
# 或在镜像里跑（免装依赖）
docker run --rm -v "$PWD":/src -w /src campuslife-ai:0.1.0 python -m unittest discover -s tests -v
```

## 设计取舍

- **答案不在图里生成**：LangGraph 节点无法边跑边 yield 到 SSE；图只负责路由与上下文装配，
  最终 token 由 `llm.stream_chat` 直连上游逐块产出，才可能"逐字上屏"。
- **不用 langchain-openai**：多一层抽象会吞掉 usage 与错误细节，直接 httpx 更可控，依赖也更少。
- **意图路由用关键词**：可预测、零 token 开销、可单测；接多 Agent 时再在 `router` 里加 LLM 分支。
- **检索失败降级**：片段为空也照常回答，并在提示词里要求明确告知"资料里没有写明"。
