# API 接口契约

> **定位**：全量接口定义，前后端联调基线，API-First 契约文档。
> **受众**：前后端开发。

---

## 1. 目的与约定

本文档是前端、后端、测试之间的统一接口依据。前后端不得分别定义不兼容的请求/响应结构。实际代码与本文档不一致时，应先确认变更，再同步修改 API 类型、测试用例和本文档。

### 响应与异常处理总则

1. HTTP 状态码表达真实 HTTP 请求结果。
2. 普通 JSON 成功响应统一使用 `code`、`message`、`data`、`request_id`。
3. 错误响应使用 `code`（与 HTTP 状态码一致）、`error_code`（业务错误标识）、`message`、`data` 和 `request_id`。
4. 若现有项目已有错误码体系，本次优先将业务错误标识从旧字段迁移至 `error_code`，不批量重命名。
5. 通用错误优先沿用 `VALIDATION_ERROR`、`UNAUTHORIZED`、`NOT_FOUND`、`SERVICE_UNAVAILABLE`、`INTERNAL_ERROR`、`BUSINESS_RULE_VIOLATION`；只有确有区分需求时才新增领域错误码。
6. 前端不得依赖 `message` 文案进行程序分支判断。
7. 204、文件下载和 SSE 等特殊响应按各自 HTTP 语义处理，不强行套普通 JSON Envelope。
8. `request_id` 贯穿请求日志和错误响应；服务端生成的 ID 带 `req_` 前缀，客户端可通过请求头 `x-request-id` 传入自有标识，合法时原样沿用并在响应头回显。
9. 不向客户端泄露数据库错误、堆栈、内部路径和密钥。

### 1.1 API 基础规则

| 项目 | 约定 |
|---|---|
| API 前缀 | `/api/v1` |
| 数据格式 | JSON；文件上传使用 `multipart/form-data` |
| 字符编码 | UTF-8 |
| ID | UUID 字符串 |
| 时间点 | RFC 3339 / ISO 8601，建议 UTC 存储，例如 `2026-10-30T12:30:00Z` |
| 日期 | `YYYY-MM-DD`，例如 `2026-11-02` |
| 本地时间 | `HH:mm`，与学校/校区配置的时区及节次配置结合使用 |
| 认证 | `Authorization: Bearer <access_token>` |
| 分页 | `page` 从 1 开始；`page_size` 默认 20，最大 100 |
| 排序 | 只允许服务端白名单字段，不接受任意 SQL 排序表达式 |
| 版本策略 | 破坏性接口变更升级 `/api/v2`，不得静默改变现有字段含义 |

### 1.2 统一成功响应

所有普通 JSON API 使用统一外层结构。`code` 为 **HTTP 状态码（整数）**，成功时为 2xx（`200` 查询/更新、`201` 创建、`202` 已接受）；成功响应**不含** `error_code`。

```json
{
  "code": 200,
  "message": "请求成功",
  "data": {},
  "request_id": "req_8f0f1e91-43c7-4d1b-9e89-2aa18d9a9b11"
}
```

列表数据：

```json
{
  "code": 200,
  "message": "请求成功",
  "data": {
    "items": [],
    "page": 1,
    "page_size": 20,
    "total": 0
  },
  "request_id": "req_8f0f1e91-43c7-4d1b-9e89-2aa18d9a9b11"
}
```

字段说明：

| 字段 | 类型 | 说明 |
|---|---|---|
| `code` | integer | HTTP 状态码；成功为 2xx |
| `message` | string | 面向用户的可读提示 |
| `data` | object \| array \| null | 业务数据；无数据时为 `null` |
| `request_id` | string | 请求追踪标识；服务端生成的 ID 带 `req_` 前缀，客户端可通过请求头 `x-request-id` 传入自有标识，合法时原样沿用并在响应头回显 |

### 1.3 统一错误响应

`code` 为 **HTTP 状态码（整数）**；`error_code` 为**字符串业务错误码**；错误响应的 `data` 固定为 `null`。

```json
{
  "code": 404,
  "error_code": "REPAIR_NOT_FOUND",
  "message": "未找到该报修工单",
  "data": null,
  "request_id": "req_8f0f1e91-43c7-4d1b-9e89-2aa18d9a9b11"
}
```

参数校验错误可选携带 `details`（字段级原因），其余错误不返回 `details`：

```json
{
  "code": 400,
  "error_code": "VALIDATION_ERROR",
  "message": "请求参数不合法",
  "data": null,
  "details": { "field": "classroom", "reason": "字段不能为空" },
  "request_id": "req_8f0f1e91-43c7-4d1b-9e89-2aa18d9a9b11"
}
```

字段说明：

| 字段 | 类型 | 说明 |
|---|---|---|
| `code` | integer | HTTP 状态码 |
| `error_code` | string | 字符串业务错误码（通用码或领域细分码，见 §1.4） |
| `message` | string | 面向用户的可读提示 |
| `data` | null | 错误响应固定为 `null` |
| `details` | object | **可选**；仅参数校验错误时出现，承载字段级原因 |
| `request_id` | string | 请求追踪标识（服务端生成的 ID 带 `req_` 前缀；客户端可经请求头 `x-request-id` 传入自有标识） |

`details` 可以省略，不得向客户端返回 SQL、堆栈、API Key、数据库连接串或内部文件路径。

### 1.4 常用 HTTP 状态码与业务错误码

错误响应的 `code` 取 HTTP 状态码，`error_code` 取下列字符串业务码。原则：**通用错误沿用通用业务码，特定领域错误采用领域细分码**。

| HTTP | 语义 | 通用业务码（error_code） |
|---:|---|---|
| 200 | 查询/更新成功 | 成功响应无 `error_code` |
| 201 | 创建成功 | 成功响应无 `error_code` |
| 202 | 异步任务已接受 | 成功响应无 `error_code` |
| 204 | 删除/退出成功且无响应体（如采用） | 成功响应无 `error_code` |
| 400 | 参数或请求格式错误 | `BAD_REQUEST`、`VALIDATION_ERROR` |
| 401 | 未登录或凭证无效 | `UNAUTHORIZED` |
| 403 | 已登录但无权限 | `FORBIDDEN` |
| 404 | 资源不存在或不可见 | `NOT_FOUND` |
| 409 | 状态冲突/重复提交 | `CONFLICT`、`INVALID_STATE_TRANSITION` |
| 413 | 上传文件过大 | `FILE_TOO_LARGE` |
| 415 | 文件类型不支持 | `UNSUPPORTED_FILE_TYPE` |
| 422 | 业务规则无法满足 | `BUSINESS_RULE_VIOLATION` |
| 429 | 请求过于频繁 | `RATE_LIMITED` |
| 500 | 未预期服务端错误 | `INTERNAL_ERROR` |
| 502/503/504 | 外部模型服务异常/不可用/超时 | `MODEL_PROVIDER_ERROR`、`SERVICE_UNAVAILABLE`、`UPSTREAM_TIMEOUT` |

已定义领域细分码（随模块落地逐步补充）：

| error_code | HTTP | 触发场景 |
|---|---:|---|
| `AUTH_INVALID_CREDENTIALS` | 401 | 登录失败（验证码错误、账号不存在、密码错误，统一同一文案，防枚举） |
| `AUTH_USERNAME_TAKEN` | 409 | 注册时用户名已被占用 |
| `SCHEDULE_SEMESTER_NOT_FOUND` | 404 | 无可用当前学期 / 指定学期不存在 |
| `SCHEDULE_SECTION_TIME_NOT_CONFIGURED` | 422 | 课程所引用节次的起止时间未配置 |
| `SCHEDULE_INVALID_SEMESTER_RANGE` | 422 | 学期起止日期配置不合法 |

### 1.5 角色与数据权限

| 角色 | 说明 | 权限原则 |
|---|---|---|
| `student` | 普通学生 | 只能读写本人资料、课表、对话、清单、报修；读取适用范围内已发布的规章和公告 |
| `service_admin` | 校园服务管理员 | 管理被授权学校/校区范围内的报修、公告等服务数据 |
| `knowledge_admin` | 知识库管理员 | 管理被授权范围内的文档、知识库和 Agent 测试配置 |
| `system_admin` | 系统管理员 | 管理账号、角色、学校和系统配置 |

**关键约束：**

1. `user_id`、角色、学校范围必须从认证后的服务端上下文获取，不得信任请求体或模型工具参数传入的身份。
2. 学生查询课表、对话、清单和报修时，服务端必须自动限定当前用户。
3. 学校/校区隔离由服务端权限策略执行。不能仅依赖前端隐藏菜单或传入 `school_id`。
4. 管理员也只能操作自己获授权的学校/校区范围。
5. 管理员发布、撤回文档/公告、处理工单、修改 Agent 配置等操作应记录审计日志。

### 1.6 初赛实现范围标记

- **P0：** 初赛核心接口，优先实现并测试。
- **P1：** 时间允许时实现，接口可以先完成契约和 Mock。
- **P2：** 后续扩展，不应阻塞初赛。

---

## 2. 健康检查与系统信息

| 方法 | 路径 | 权限 | 优先级 | 说明 |
|---|---|---|---|---|
| GET | `/api/v1/health` | 公开 | P0 | 后端进程健康检查 |
| GET | `/api/v1/health/database` | 公开/内部部署可限制 | P0 | 数据库连通性检查，不返回连接信息 |
| GET | `/api/v1/system/info` | 管理员 | P1 | 展示应用版本、环境和功能开关，不暴露敏感配置 |

`GET /api/v1/health` 示例：

```json
{
  "code": 200,
  "message": "服务正常",
  "data": { "status": "ok", "version": "0.1.0" },
  "request_id": "req_8f0f1e91-43c7-4d1b-9e89-2aa18d9a9b11"
}
```

---

## 3. 认证与个人信息

初赛建议先实现账号密码登录和服务端角色校验。密码只存 Argon2 哈希；访问令牌由后端签发。若采用 JWT，必须配置有效期和签名密钥；退出登录应按实际令牌策略撤销或使令牌失效，不得宣称仅清空前端状态即可完成服务端退出。

| 方法 | 路径 | 权限 | 优先级 | 说明 |
|---|---|---|---|---|
| GET | `/api/v1/auth/captcha` | 公开 | P0 | 获取图形验证码 |
| POST | `/api/v1/auth/login` | 公开 | P0 | 登录并获取访问令牌 |
| POST | `/api/v1/auth/register` | 公开 | P0 | 注册新账号 |
| POST | `/api/v1/auth/logout` | 登录用户 | P0 | 退出/撤销当前会话（取决于令牌实现） |
| GET | `/api/v1/me` | 登录用户 | P0 | 获取当前用户资料及角色 |
| PATCH | `/api/v1/me` | 登录用户 | P1 | 修改允许用户修改的个人资料字段 |
| GET | `/api/v1/me/dashboard` | 学生 | P0 | 首页聚合数据 |
| GET | `/api/v1/admin/users` | 系统管理员 | P1 | 用户列表及筛选 |
| GET | `/api/v1/admin/users/{user_id}` | 系统管理员 | P1 | 用户详情 |
| PATCH | `/api/v1/admin/users/{user_id}/roles` | 系统管理员 | P1 | 角色调整，必须审计 |

### 3.1 登录请求

`POST /api/v1/auth/login`（公开）

```json
{
  "username": "demo_student",
  "password": "用户输入的密码",
  "code_key": "uuid",
  "security_code": "A2B3"
}
```

- `code_key` / `security_code` 为**可选**字段：`CAPTCHA_ENABLED=true`（默认）时必填，缺失返回 400 `VALIDATION_ERROR`；为 `false` 时忽略（演示/联调开关）。
- `security_code` 大小写不敏感（比对前 trim + 转小写）。
- 验证码错误、账号不存在、密码错误统一返回同一文案 `用户名或密码错误` 与同一 `error_code`，防账号枚举。

成功响应（HTTP 200）：

```json
{
  "code": 200,
  "message": "登录成功",
  "data": {
    "access_token": "<token>",
    "token_type": "Bearer",
    "expires_at": "2026-10-30T14:00:00Z",
    "user": {
      "id": "uuid",
      "username": "demo_student",
      "display_name": "演示学生",
      "roles": ["student"],
      "school_id": "uuid",
      "campus_id": "uuid"
    }
  },
  "request_id": "req_8f0f1e91-43c7-4d1b-9e89-2aa18d9a9b11"
}
```

失败响应（HTTP 401）：

```json
{
  "code": 401,
  "error_code": "AUTH_INVALID_CREDENTIALS",
  "message": "用户名或密码错误",
  "data": null,
  "request_id": "req_8f0f1e91-43c7-4d1b-9e89-2aa18d9a9b11"
}
```

### 3.2 当前用户资料

`GET /api/v1/me` 响应 `data`：

```json
{
  "id": "uuid",
  "username": "demo_student",
  "display_name": "演示学生",
  "student_no": "可选演示学号",
  "school_id": "uuid",
  "school_name": "示例学校",
  "campus_id": "uuid",
  "college": "示例学院",
  "major": "计算机相关专业",
  "grade": 2026,
  "roles": ["student"]
}
```

`school_id`、角色等关键字段不得由学生通过 `PATCH /me` 自行修改。

### 3.3 首页聚合数据

`GET /api/v1/me/dashboard?date=2026-10-30`

响应 `data` 建议包含：

```json
{
  "profile": { "display_name": "演示学生", "school_name": "示例学校" },
  "today_schedule": [],
  "todo_summary": { "incomplete_checklist_items": 0 },
  "repair_summary": { "submitted": 0, "processing": 0, "pending_confirmation": 0 },
  "unread_announcement_count": 0,
  "recent_announcements": []
}
```

各字段必须从真实业务数据聚合；尚未实现的模块返回空数组/零值，不允许使用固定假数据冒充实时数据。

### 3.4 获取图形验证码

`GET /api/v1/auth/captcha`（公开）

响应 `data`：

```json
{
  "code_key": "uuid",
  "captcha_picture": "data:image/png;base64,<...>"
}
```

- `code_key`：本次验证码标识，登录/注册时回传。
- `captcha_picture`：PNG 图片的 data URI（`data:image/png;base64,...`）。
- 默认 300 秒内有效、**一次性**（校验即消费）；`CAPTCHA_ENABLED=true` 时登录/注册必须携带并校验。

### 3.5 注册请求

`POST /api/v1/auth/register`（公开）

```json
{
  "username": "demo_student",
  "password": "用户输入的密码",
  "code_key": "uuid",
  "security_code": "A2B3"
}
```

- `code_key` / `security_code` 为**可选**字段：`CAPTCHA_ENABLED=true`（默认）时必填，缺失返回 400 `VALIDATION_ERROR`；为 `false` 时忽略。
- `security_code` 大小写不敏感（比对前 trim + 转小写）。
- `username` 仅允许字母与数字，长度不超过 150；`password` 长度 6–1024。
- 用户名已被占用返回 409 `AUTH_USERNAME_TAKEN`。

创建成功返回 HTTP 201：

```json
{
  "code": 201,
  "message": "注册成功",
  "data": { "id": "uuid", "username": "demo_student" },
  "request_id": "req_8f0f1e91-43c7-4d1b-9e89-2aa18d9a9b11"
}
```

---

## 4. 课程与日程

### 4.1 API 清单

| 方法 | 路径 | 权限 | 优先级 | 说明 |
|---|---|---|---|---|
| GET | `/api/v1/semesters/current` | 学生 | P0 | 获取当前学期及教学周配置 |
| GET | `/api/v1/schedule/today` | 学生 | P0 | 查询本人今日课表 |
| GET | `/api/v1/schedule/week` | 学生 | P0 | 查询本人某周课表 |
| GET | `/api/v1/courses` | 学生 | P0 | 查询本人课程安排 |
| POST | `/api/v1/courses` | 学生 | P0 | 手动添加本人课程安排 |
| PATCH | `/api/v1/courses/{course_schedule_id}` | 学生 | P1 | 修改本人课程安排 |
| DELETE | `/api/v1/courses/{course_schedule_id}` | 学生 | P0 | 删除本人课程安排 |
| POST | `/api/v1/schedule/import` | 学生 | P0 | 上传约定模板的 CSV/Excel |
| GET | `/api/v1/schedule/import-jobs/{job_id}` | 学生 | P0 | 查询导入任务结果 |
| GET | `/api/v1/admin/semesters` | 服务管理员/系统管理员 | P1 | 学期配置管理 |
| POST | `/api/v1/admin/semesters` | 系统管理员 | P1 | 创建学期及节次时间配置 |

### 4.2 查询参数

`GET /api/v1/schedule/week`

| 参数 | 类型 | 必填 | 说明 |
|---|---|---:|---|
| `week_start` | string | 否 | 周一日期，格式 `YYYY-MM-DD`；不传则按当前日期计算 |
| `semester_id` | UUID | 否 | 学期 ID；不传则使用当前学期 |

`GET /api/v1/schedule/today` 可选参数：`date=YYYY-MM-DD`。学生只能查询当前允许查询范围内的本人课程，是否允许查询历史日期由产品规则决定。

### 4.3 课程安排创建请求

`POST /api/v1/courses`

```json
{
  "semester_id": "uuid",
  "course_name": "数据结构",
  "course_code": "CS201",
  "teacher": "张老师",
  "weekday": 1,
  "start_section": 1,
  "end_section": 2,
  "start_week": 1,
  "end_week": 16,
  "week_type": "every",
  "classroom": "教学楼 A101",
  "note": null
}
```

`week_type` 仅允许 `every`、`odd`、`even`。后端检查星期范围、节次范围、周数范围、学期归属及课程时间冲突。用户身份来自认证上下文，禁止请求体传入 `student_id`。

### 4.4 周课表响应

```json
{
  "semester": { "id": "uuid", "name": "2026-2027 学年第一学期" },
  "week_start": "2026-10-26",
  "teaching_week": 8,
  "courses": [
    {
      "id": "uuid",
      "course_name": "数据结构",
      "weekday": 1,
      "start_section": 1,
      "end_section": 2,
      "start_time": "08:00",
      "end_time": "09:40",
      "classroom": "教学楼 A101",
      "teacher": "张老师",
      "week_type": "every"
    }
  ]
}
```

### 4.5 课表导入

`POST /api/v1/schedule/import` 使用 `multipart/form-data`，字段：

- `file`：CSV 或 Excel 文件。
- `semester_id`：目标学期 UUID。

返回 `202 Accepted`：

```json
{ "job_id": "uuid", "status": "queued" }
```

导入任务结果应包含成功数量、失败数量、行号及错误原因。初赛只保证一种明确模板格式，不承诺自动兼容任意教务系统导出文件。

---

## 5. 校园报修

### 5.1 API 清单

| 方法 | 路径 | 权限 | 优先级 | 说明 |
|---|---|---|---|---|
| GET | `/api/v1/repair-categories` | 登录用户 | P0 | 获取可用报修分类 |
| POST | `/api/v1/repairs` | 学生 | P0 | 手动提交报修 |
| GET | `/api/v1/repairs` | 学生 | P0 | 查询本人报修列表 |
| GET | `/api/v1/repairs/{ticket_id}` | 工单本人/授权管理员 | P0 | 查询工单详情 |
| GET | `/api/v1/repairs/{ticket_id}/events` | 工单本人/授权管理员 | P0 | 查询工单流转历史 |
| POST | `/api/v1/repairs/{ticket_id}/cancel` | 工单本人 | P1 | 在允许状态下取消工单 |
| POST | `/api/v1/repairs/{ticket_id}/confirm-completion` | 工单本人 | P0 | 学生确认维修完成 |
| GET | `/api/v1/admin/repairs` | 服务管理员 | P0 | 管理范围内工单列表 |
| GET | `/api/v1/admin/repairs/{ticket_id}` | 服务管理员 | P0 | 管理员查看工单详情 |
| POST | `/api/v1/admin/repairs/{ticket_id}/accept` | 服务管理员 | P0 | 受理工单 |
| POST | `/api/v1/admin/repairs/{ticket_id}/reject` | 服务管理员 | P1 | 退回工单并说明原因 |
| POST | `/api/v1/admin/repairs/{ticket_id}/assign` | 服务管理员 | P1 | 分配处理人（初赛可选） |
| POST | `/api/v1/admin/repairs/{ticket_id}/start` | 服务管理员 | P0 | 开始处理 |
| POST | `/api/v1/admin/repairs/{ticket_id}/request-confirmation` | 服务管理员 | P0 | 标记维修完成并请求学生确认 |
| POST | `/api/v1/admin/repairs/{ticket_id}/reopen` | 服务管理员 | P1 | 对有依据的争议工单重新处理 |

### 5.2 创建报修请求

`POST /api/v1/repairs`

```json
{
  "category_id": "uuid",
  "campus_id": "uuid",
  "building": "5号宿舍楼",
  "room": "302",
  "location_detail": "卫生间",
  "description": "水龙头持续漏水，关闭后仍然漏水",
  "attachment_ids": []
}
```

后端必须从认证上下文获取 `user_id` 和授权学校范围。附件 ID 必须属于当前用户且通过文件校验。创建成功返回 `201 Created` 和工单编号。

### 5.3 工单状态机

允许状态：

- `submitted`：待受理
- `accepted`：已受理
- `processing`：处理中
- `pending_confirmation`：待学生确认
- `completed`：已完成
- `rejected`：已退回
- `cancelled`：已取消

建议初赛状态转换：

```text
submitted -> accepted -> processing -> pending_confirmation -> completed
     |          |             |                  |
     +-> rejected             +------------------+
     +-> cancelled（符合取消条件时）
```

任何状态变化必须调用领域服务校验操作者角色、当前状态和目标状态，并向 `repair_ticket_events` 写入历史。禁止提供允许客户端任意设置 `status` 的通用 PATCH 接口。

### 5.4 报修列表筛选

学生：`status`、`page`、`page_size`。服务端自动限定本人。  
管理员：额外支持 `school_id`、`campus_id`、`category_id`、`created_from`、`created_to`，但仍需校验管理员授权范围。

### 5.5 工单创建与 Agent 确认

Agent 不能绕过确认直接创建工单。推荐流程：

1. Agent 先返回提取出的字段和缺失项。
2. 前端展示预览，学生确认。
3. Agent/前端提交已确认信息到 `POST /api/v1/repairs`，或调用下文的确认动作接口。
4. 后端重新校验字段、用户权限、附件和重复提交。

若采用统一 Agent 待确认动作机制，实际写入只能由服务端保存的待执行动作触发，不能相信客户端自行拼装的工具参数。

---

## 6. 规章文档与知识库

### 6.1 管理员文档 API

| 方法 | 路径 | 权限 | 优先级 | 说明 |
|---|---|---|---|---|
| GET | `/api/v1/admin/documents` | 知识库管理员 | P0 | 文档列表和筛选 |
| POST | `/api/v1/admin/documents` | 知识库管理员 | P0 | 上传文档并创建入库任务 |
| GET | `/api/v1/admin/documents/{document_id}` | 知识库管理员 | P0 | 文档详情和处理状态 |
| GET | `/api/v1/admin/documents/{document_id}/chunks` | 知识库管理员 | P1 | 查看解析后的知识片段 |
| POST | `/api/v1/admin/documents/{document_id}/reprocess` | 知识库管理员 | P0 | 重新处理文档 |
| POST | `/api/v1/admin/documents/{document_id}/publish` | 知识库管理员 | P0 | 审核并发布文档 |
| POST | `/api/v1/admin/documents/{document_id}/archive` | 知识库管理员 | P1 | 归档文档 |
| DELETE | `/api/v1/admin/documents/{document_id}` | 知识库管理员 | P1 | 软删除/撤销上传；需保护历史引用 |
| POST | `/api/v1/admin/knowledge/search-test` | 知识库管理员 | P0 | 单独测试检索结果 |

### 6.2 上传请求

`POST /api/v1/admin/documents` 使用 `multipart/form-data`：

| 字段 | 类型 | 必填 | 说明 |
|---|---|---:|---|
| `file` | file | 是 | 初版支持 TXT、MD 和可提取文字的 PDF；DOCX 视解析能力启用 |
| `title` | string | 是 | 文件标题 |
| `document_no` | string | 否 | 文件编号 |
| `issuing_authority` | string | 是 | 发布单位 |
| `school_id` | UUID | 是 | 文件所属学校，需管理员有权管理 |
| `campus_id` | UUID/null | 否 | 适用校区 |
| `effective_from` | date/null | 否 | 生效日期 |
| `effective_to` | date/null | 否 | 失效日期 |
| `version_label` | string | 否 | 版本标识 |

返回 `202 Accepted`：

```json
{
  "document_id": "uuid",
  "ingestion_job_id": "uuid",
  "status": "queued"
}
```

### 6.3 文档状态

`uploaded`、`processing`、`pending_review`、`published`、`failed`、`archived`。只有 `published` 且日期有效、学校/校区范围匹配的文档，才能进入学生默认检索结果。

### 6.4 入库任务查询

`GET /api/v1/admin/documents/{document_id}` 示例：

```json
{
  "document": {
    "id": "uuid",
    "title": "学生手册",
    "status": "processing",
    "chunk_count": 0,
    "effective_from": "2026-09-01",
    "effective_to": null
  },
  "job": {
    "id": "uuid",
    "status": "processing",
    "stage": "embedding",
    "progress": 65,
    "error_message": null
  }
}
```

进度值为可选估算值；如果后端无法准确测量，不应伪造百分比，可只返回 `stage` 和 `status`。

### 6.5 检索测试

`POST /api/v1/admin/knowledge/search-test`

```json
{
  "query": "缓考申请需要什么材料？",
  "top_k": 5,
  "school_id": "uuid",
  "campus_id": "uuid"
}
```

响应应包含片段 ID、文档标题、条款/页码、命中内容摘要和检索分数。管理员测试接口也必须校验授权范围。

---

## 7. AI 助手、对话和待确认动作

### 7.1 API 清单

| 方法 | 路径 | 权限 | 优先级 | 说明 |
|---|---|---|---|---|
| POST | `/api/v1/assistant/chat` | 登录用户 | P0 | 统一 AI 对话、RAG 查询和只读工具调用 |
| GET | `/api/v1/conversations` | 登录用户 | P0 | 本人对话列表 |
| GET | `/api/v1/conversations/{conversation_id}` | 对话本人 | P0 | 对话详情及引用 |
| DELETE | `/api/v1/conversations/{conversation_id}` | 对话本人 | P1 | 删除/归档本人会话（按数据保留策略） |
| POST | `/api/v1/assistant/actions/{action_id}/confirm` | 动作所属用户 | P0 | 确认并执行待处理写操作 |
| POST | `/api/v1/assistant/actions/{action_id}/cancel` | 动作所属用户 | P0 | 取消待处理动作 |
| POST | `/api/v1/messages/{message_id}/feedback` | 消息所属用户 | P0 | 对 AI 回答提交反馈 |

### 7.2 聊天请求（SSE 流式）

`POST /api/v1/assistant/chat`

```json
{
  "conversation_id": null,
  "message": "我明天下午有课吗？",
  "client_request_id": "optional-uuid"
}
```

- `conversation_id` 为空时创建新会话；非空时必须校验会话归属。
- `client_request_id` 可用于客户端重试去重，避免网络重试产生重复消息。
- 当前用户、角色、学校范围由服务端认证上下文提供。
- 初版采用普通 JSON 响应；后续可增加 SSE 流式接口，但不能在没有稳定取消、错误和引用事件协议时仓促接入。

响应 `data`：

```json
{
  "conversation_id": "uuid",
  "message_id": "uuid",
  "intent": "schedule_query",
  "answer": "根据你的课表，明天下午有一节操作系统。",
  "sources": [],
  "business_data": {
    "type": "schedule",
    "items": []
  },
  "pending_action": null,
  "follow_up_questions": []
}
```

字段规则：

- `intent`：`regulation_query`、`workflow_query`、`schedule_query`、`repair_create`、`repair_status_query`、`announcement_query`、`general_help` 或 `unknown`。
- `sources`：仅包含本次检索实际返回且后端验证过的来源。
- `business_data`：可选；课程、工单等结构化结果必须来自业务服务。
- `pending_action`：当需要用户确认写操作时返回待确认摘要；不能在聊天请求中直接完成未经确认的写操作。
- `follow_up_questions`：可选的补充问题建议。

来源结构：

```json
{
  "chunk_id": "uuid",
  "document_id": "uuid",
  "document_title": "学生手册",
  "article_number": "第三章第十二条",
  "page_number": 8,
  "excerpt": "与回答相关的原文片段"
}
```

### 7.3 待确认动作

`POST /api/v1/assistant/actions/{action_id}/confirm`

```json
{
  "client_request_id": "optional-uuid"
}
```

服务端从数据库读取该用户对应的待确认动作及已验证参数，重新执行权限、字段、状态和幂等校验。客户端不传 `user_id`、角色或可任意修改的工具参数。相同动作重复确认应返回已有执行结果或明确的冲突响应，不得重复创建工单。

### 7.4 反馈

`POST /api/v1/messages/{message_id}/feedback`

```json
{
  "rating": "negative",
  "reason": "引用依据与问题不匹配",
  "comment": "可选补充说明"
}
```

`rating` 允许 `positive` / `negative`。后端校验该消息属于当前用户。

---

## 8. 智能办事与个人清单

### 8.1 API 清单

| 方法 | 路径 | 权限 | 优先级 | 说明 |
|---|---|---|---|---|
| GET | `/api/v1/workflows` | 登录用户 | P1 | 已发布办事事项列表 |
| GET | `/api/v1/workflows/{workflow_id}` | 登录用户 | P1 | 办事事项详情及来源 |
| POST | `/api/v1/assistant/workflows/preview` | 登录用户 | P1 | AI 生成办事流程/清单预览，不直接保存 |
| GET | `/api/v1/checklists` | 学生 | P1 | 本人清单列表 |
| POST | `/api/v1/checklists` | 学生 | P1 | 创建手动清单或确认后的清单 |
| GET | `/api/v1/checklists/{checklist_id}` | 清单本人 | P1 | 清单详情 |
| PATCH | `/api/v1/checklists/{checklist_id}/items/{item_id}` | 清单本人 | P1 | 修改条目完成状态 |
| DELETE | `/api/v1/checklists/{checklist_id}` | 清单本人 | P1 | 删除本人清单 |
| GET | `/api/v1/admin/workflows` | 知识库管理员/系统管理员 | P1 | 管理端事项列表 |
| POST | `/api/v1/admin/workflows` | 知识库管理员/系统管理员 | P1 | 创建事项模板 |
| PATCH | `/api/v1/admin/workflows/{workflow_id}` | 知识库管理员/系统管理员 | P1 | 修改事项模板 |
| POST | `/api/v1/admin/workflows/{workflow_id}/publish` | 知识库管理员/系统管理员 | P1 | 发布事项模板 |

`preview` 结果必须区分"文件明确规定"和"AI 整理建议"。没有来源的材料、时间和部门不得被描述为官方要求。初赛时间不足时，可先将办事能力并入 RAG 问答，清单保存功能后置。

---

## 9. 校园公告与消息

### 9.1 API 清单

| 方法 | 路径 | 权限 | 优先级 | 说明 |
|---|---|---|---|---|
| GET | `/api/v1/announcements` | 登录用户 | P1 | 已发布且适用的公告列表 |
| GET | `/api/v1/announcements/{announcement_id}` | 登录用户 | P1 | 公告详情 |
| POST | `/api/v1/announcements/{announcement_id}/read` | 登录用户 | P1 | 标记公告已读 |
| GET | `/api/v1/notifications` | 登录用户 | P1 | 本人通知列表 |
| POST | `/api/v1/notifications/{notification_id}/read` | 通知本人 | P1 | 标记通知已读 |
| GET | `/api/v1/admin/announcements` | 服务管理员 | P1 | 管理端公告列表 |
| POST | `/api/v1/admin/announcements` | 服务管理员 | P1 | 创建公告草稿 |
| PATCH | `/api/v1/admin/announcements/{announcement_id}` | 服务管理员 | P1 | 修改公告草稿 |
| POST | `/api/v1/admin/announcements/{announcement_id}/publish` | 服务管理员 | P1 | 审核并发布公告 |
| POST | `/api/v1/admin/announcements/{announcement_id}/withdraw` | 服务管理员 | P1 | 撤回公告 |

公告状态建议：`draft`、`published`、`withdrawn`、`expired`。AI 仅可生成公告草稿/提取字段，发布必须由有权限的管理员明确确认。

---

## 10. 管理端统计、Agent 配置与评估

| 方法 | 路径 | 权限 | 优先级 | 说明 |
|---|---|---|---|---|
| GET | `/api/v1/admin/dashboard` | 对应管理员 | P1 | 管理工作台聚合数据 |
| GET | `/api/v1/admin/statistics/overview` | 对应管理员 | P1 | 文档、问答、工单等概览 |
| GET | `/api/v1/admin/agent/config` | 知识库管理员 | P1 | 查询非敏感 Agent 配置 |
| PUT | `/api/v1/admin/agent/config` | 知识库管理员 | P1 | 更新 Prompt、检索参数和工具白名单 |
| GET | `/api/v1/admin/evaluations/cases` | 知识库管理员 | P1 | 评测问题列表 |
| POST | `/api/v1/admin/evaluations/cases` | 知识库管理员 | P1 | 创建评测用例 |
| PATCH | `/api/v1/admin/evaluations/cases/{case_id}` | 知识库管理员 | P1 | 修改评测用例 |
| POST | `/api/v1/admin/evaluations/runs` | 知识库管理员 | P1 | 发起评测任务 |
| GET | `/api/v1/admin/evaluations/runs/{run_id}` | 知识库管理员 | P1 | 查看评测结果 |

Agent 配置接口不得返回 API Key 明文。只能返回服务商标识、模型名称、密钥是否已配置等非敏感信息。密钥更新应采用单独的安全配置流程，或在部署环境中设置。

---

## 11. Agent 内部工具契约

这些是 Rust 后端内部工具，不直接暴露为任意 HTTP 接口。工具执行时从服务端请求上下文取得用户身份和数据范围。

| 工具名 | 类型 | 必要参数 | 结果/约束 |
|---|---|---|---|
| `search_regulations` | 只读 | `query`、可选 `top_k` | 返回有效、已发布且适用的规章片段及来源 |
| `get_document_detail` | 只读 | `document_id` | 仅返回当前用户可访问的文件信息 |
| `get_workflow_rules` | 只读 | `workflow_code` 或事项关键词 | 返回流程规则及其来源 |
| `get_schedule` | 只读 | `date` 或 `week_start` | 只查询当前用户本人课表 |
| `get_repair_tickets` | 只读 | 可选 `status` | 学生只查本人；管理员按授权范围查询 |
| `get_campus_announcements` | 只读 | 可选关键词/时间范围 | 只返回已发布且当前有效的公告 |
| `create_repair_ticket` | 写入 | 已确认的报修字段 | 仅由服务端待确认动作触发；重复请求幂等 |
| `generate_checklist` | 写入 | 已确认事项和清单内容 | 清单归属当前用户，项目需保留来源标识 |

工具安全要求：

1. 不提供通用 SQL 工具、任意文件工具、Shell 工具或任意 URL 请求工具。
2. 工具参数使用明确的 Serde 结构并校验枚举、长度、范围和资源归属。
3. 模型提供的 `user_id`、`school_id`、角色等字段一律忽略或拒绝；使用服务端上下文。
4. 写操作必须经过用户确认、权限检查和幂等保护。
5. 工具调用、结果、失败原因应记录必要审计信息，但不记录密钥和不必要的个人敏感数据。

---

## 12. 文件上传约定

初赛文件上传至少覆盖规章文档、课表模板和报修附件（附件可作为 P1）。

- 默认最大文件大小由后端配置，初赛建议文档不超过 20 MB，图片不超过 5 MB；若调整应同步前后端。
- 服务端检查扩展名、MIME 和文件内容，不信任浏览器声明的 MIME。
- 使用随机文件名，原始文件名只作为元数据保存。
- 文件存储位置不得直接暴露为静态目录；下载必须校验权限。
- 限制支持的文件类型；禁止上传可执行文件。
- 文件上传失败不得留下状态为成功的数据库记录。
- 开发环境可使用本地存储抽象；生产部署再切换对象存储，不改变业务 API。

建议统一的上传响应：

```json
{
  "file_id": "uuid",
  "original_name": "学生手册.pdf",
  "size": 102400,
  "status": "stored"
}
```

如初赛只在文档上传接口中直接存文件，不必额外开发通用文件 API。

---

## 13. 前后端联调规则

### 13.1 类型同步

1. 前端统一通过 `project/frontend/src/api/http.ts` 发起请求，不在页面内散落 URL（该目录为目标结构，尚未创建）。
2. 前端类型放入 `project/frontend/src/types/`，与本文档字段保持一致。
3. 后端 DTO 与数据库模型分离；不得直接把 SQLx 数据库实体作为公开 API 响应。
4. API 字段变更必须先更新本文档和前端类型，再合并后端实现。

### 13.2 Mock 数据约定

1. 开发阶段允许 Mock，但 Mock 字段必须与接口契约一致；接入真实 API 后删除或明确标记演示数据。
2. Mock 层已用 `vite-plugin-mock-dev-server` 实现（`project/frontend/mock/`），在 dev server 中间件层拦截 `/api/v1/*` 请求。
3. Mock 响应遵循统一包络 `{ code: 200, message: "ok", data }`，与 `request.ts` 响应拦截器对齐。
4. 涵盖全部 16 个 API 模块（auth/home/hall/mine/profile/todo/notice/regulation/apply/ai/announcements/documents/repair/schedule/assistant/workflow），包括 SSE 流式接口模拟。
5. 后端就绪后移除 `vite.config.ts` 中 `mockDevServerPlugin` 配置即可切换真实后端，API 文件无需改动。

### 13.3 联调环境

1. 时间字段按统一格式处理；课表的本地日期/节次由学校时区与课时配置决定。
2. 所有列表接口应有分页或明确的数量上限。
3. 对创建报修、创建清单等写操作处理重复提交。
4. 前端路由守卫不是安全边界；后端每个受保护接口均须执行授权。

---

## 14. 初赛最小 API 交付清单

时间有限时，优先保证以下闭环可运行：

### 14.1 必须完成（P0）

- [ ] `GET /api/v1/health`
- [ ] `GET /api/v1/health/database`
- [ ] `POST /api/v1/auth/login`
- [ ] `GET /api/v1/me`
- [ ] `GET /api/v1/me/dashboard`
- [ ] `GET /api/v1/schedule/today`
- [ ] `GET /api/v1/schedule/week`
- [ ] `POST /api/v1/courses`
- [ ] `GET /api/v1/courses`
- [ ] `DELETE /api/v1/courses/{course_schedule_id}`
- [ ] `POST /api/v1/schedule/import`
- [ ] `GET /api/v1/schedule/import-jobs/{job_id}`
- [ ] `GET /api/v1/repair-categories`
- [ ] `POST /api/v1/repairs`
- [ ] `GET /api/v1/repairs`
- [ ] `GET /api/v1/repairs/{ticket_id}`
- [ ] `GET /api/v1/repairs/{ticket_id}/events`
- [ ] 管理端受理、开始处理、请求学生确认工单接口
- [ ] `POST /api/v1/admin/documents`
- [ ] `GET /api/v1/admin/documents`
- [ ] `GET /api/v1/admin/documents/{document_id}`
- [ ] `POST /api/v1/admin/documents/{document_id}/reprocess`
- [ ] `POST /api/v1/admin/documents/{document_id}/publish`
- [ ] `POST /api/v1/assistant/chat`
- [ ] `GET /api/v1/conversations`
- [ ] `GET /api/v1/conversations/{conversation_id}`
- [ ] `POST /api/v1/assistant/actions/{action_id}/confirm`
- [ ] `POST /api/v1/messages/{message_id}/feedback`

### 14.2 时间允许再完成（P1）

- [ ] 课程编辑、学期管理
- [ ] 工单退回、取消、分派和重新打开
- [ ] 知识片段查看和检索测试
- [ ] 办事流程模板及个人清单
- [ ] 公告和消息中心
- [ ] Agent 配置、测试集和评测记录
- [ ] 管理端统计和用户管理

---

## 15. 变更记录

| 版本 | 日期 | 变更 |
|---|---|---|
| V1.0 | 2026-10-30 | 建立 CampusLife 初赛 API 契约，定义认证、课表、报修、知识库、AI 助手、办事清单、公告和管理端接口 |
| V1.1 | 2026-10-31 | 统一响应包络改为「`code`（HTTP 状态码整数）+ `message` + `data` + `request_id`」，错误响应增加字符串业务错误码 `error_code`（`data` 固定 `null`）；新增图形验证码 `/auth/captcha` 与注册 `/auth/register` 契约，登录请求扩展 `code_key`/`security_code` |