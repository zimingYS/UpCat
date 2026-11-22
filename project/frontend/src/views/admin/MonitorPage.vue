<template>
  <div class="admin-shell is-flow">
    <AdminHero
      title="智能体监控"
      subtitle="查看 AI 对话的意图识别、节点链路与 token 消耗，管理模型密钥与提示词"
    >
      <template #actions>
        <el-button :icon="Refresh" :loading="loading" @click="reload">刷新</el-button>
      </template>

      <template #stats>
        <AdminStat :value="stats.total" label="总运行数" />
        <AdminStat :value="stats.success" label="成功" tone="ok" />
        <AdminStat :value="stats.failed" label="失败" tone="danger" />
        <AdminStat :value="`${stats.avg_cost_ms}ms`" label="平均耗时" tone="muted" />
        <AdminStat :value="stats.total_tokens" label="累计 Token" />
        <AdminStat :value="stats.running" label="进行中" tone="primary" />
      </template>
    </AdminHero>

    <!-- 引擎未接入时明确说明数据来源，避免把 0 条误读成故障 -->
    <el-alert
      v-if="!stats.engine_configured"
      type="info"
      show-icon
      :closable="false"
      title="AI 引擎尚未接入"
      description="配置 AI_BASE_URL / AI_API_KEY 并启动 LangGraph 服务后，每次对话都会在这里生成一条运行记录。当前显示的是真实空数据，不是加载失败。"
    />

    <!-- Key 与 Token 管理 -->
    <div class="section-label">
      <span class="label-bar"></span>
      <b>Key 与 Token 管理</b>
      <small>AI 模型密钥、内网令牌与 API 余额记录</small>
    </div>
    <div class="key-mgmt-grid">
      <!-- API Key 管理 -->
      <div class="key-card">
        <h3 class="key-card-title">API Key 管理</h3>
        <p class="key-card-desc">
          三个功能槽位恒定显示（未填写也在）：对着槽位填入密钥，保存立即生效，不用重启服务。
        </p>
        <!-- 运行时密钥槽位：无论数据库有没有记录，对话 / 向量化 / 联网搜索三个槽恒定出现 -->
        <div class="slot-strip">
          <div v-for="s in keySlots" :key="s.kind" class="slot-card" :class="{ filled: s.has_key }">
            <div class="slot-head">
              <i class="usage-tag" :class="usageClassOf(s.usage)">{{ s.usage }}</i>
              <span class="slot-state" :class="s.has_key ? 'ok' : 'missing'">
                {{ s.has_key ? "已配置" : "待填写" }}
              </span>
            </div>
            <div class="slot-provider">{{ s.provider_hint }}</div>
            <div v-if="s.base_url" class="slot-url" :title="s.base_url">{{ s.base_url }}</div>
            <div class="slot-key">
              {{ s.has_key ? s.masked_key : "尚未填写，对应功能不生效" }}
            </div>
            <button
              type="button"
              class="slot-btn"
              :class="{ primary: !s.has_key }"
              @click="handleSlotFill(s)"
            >
              {{ s.has_key ? "更换 Key" : "填入 Key" }}
            </button>
          </div>
        </div>
        <div class="key-table">
          <div class="key-row key-head-row">
            <span>供应商 / 用途</span><span>密钥</span><span>状态</span><span>余额</span><span>操作</span>
          </div>
          <div v-for="k in apiKeys" :key="k.id" class="key-row">
            <span class="key-provider">
              <i class="provider-dot" :class="k.status" />
              <span class="provider-main">
                <span class="provider-name">{{ k.provider }}</span>
                <span class="usage-tags">
                  <i
                    v-for="u in k.usages"
                    :key="u"
                    class="usage-tag"
                    :class="usageClassOf(u)"
                  >{{ u }}</i>
                  <i
                    v-if="!k.usages.length"
                    class="usage-tag none"
                    title="该供应商名与当前对话 / 向量化 / 联网搜索的运行配置都不匹配，运行时不会调用这把密钥；可在编辑里改成标准供应商名"
                  >未参与调用</i>
                </span>
              </span>
            </span>
            <span class="key-secret">
              <code class="secret-text" :class="{ revealed: Boolean(revealedKeys[k.id]) }">
                {{ revealedKeys[k.id] || k.masked_key }}
              </code>
              <button
                type="button"
                class="secret-btn"
                :title="revealedKeys[k.id] ? '隐藏密钥' : '显示完整密钥'"
                :aria-label="revealedKeys[k.id] ? '隐藏密钥' : '显示完整密钥'"
                @click="toggleReveal(k)"
              >
                <el-icon><Hide v-if="revealedKeys[k.id]" /><View v-else /></el-icon>
              </button>
              <button
                v-if="revealedKeys[k.id]"
                type="button"
                class="secret-btn"
                title="复制密钥"
                aria-label="复制密钥"
                @click="copyKey(k)"
              >
                <el-icon><CopyDocument /></el-icon>
              </button>
            </span>
            <span class="key-status" :class="k.status">{{ statusLabelOf(k.status) }}</span>
            <span v-if="k.balance_checked_at" class="key-balance" :class="{ low: k.balance < 10 }">
              ¥{{ k.balance.toFixed(2) }}
            </span>
            <span v-else class="key-balance unknown" :title="balanceHintOf(k)">未查询</span>
            <span class="key-actions">
              <button type="button" @click="handleKeyAction(k, 'refresh')">刷新</button>
              <button type="button" @click="handleKeyAction(k, 'edit')">编辑</button>
              <button type="button" class="danger" @click="handleDeleteKey(k)">删除</button>
            </span>
          </div>
        </div>
        <button type="button" class="key-add-btn" @click="handleAddKey">+ 添加 API Key</button>
      </div>

      <!-- Python Token 管理 -->
      <div class="key-card">
        <h3 class="key-card-title">Python 服务 Token</h3>
        <p class="key-card-desc">Rust ↔ Python 内网互信令牌（INTERNAL_TOKEN）。</p>
        <p class="key-card-desc key-card-note">
          该令牌由部署环境文件的 INTERNAL_TOKEN 决定，改这里不生效（它是内网互信的根，放库里等于用 A 保护 A）；此处仅展示状态。
        </p>
        <div class="token-info">
          <div class="token-row">
            <span class="token-label">令牌</span>
            <span class="token-value">{{ pythonToken.masked }}</span>
            <button type="button" class="token-btn" @click="handleTokenAction('copy')">复制</button>
          </div>
          <div class="token-row">
            <span class="token-label">状态</span>
            <span class="token-status" :class="pythonToken.active ? 'active' : 'inactive'">
              {{ pythonToken.active ? "已激活" : pythonToken.configured ? "已配置未连通" : "未配置" }}
            </span>
          </div>
          <div class="token-row">
            <span class="token-label">AI 服务</span>
            <span class="token-status" :class="pythonToken.reachable ? 'active' : 'inactive'">
              {{ pythonToken.reachable ? "可达" : "不可达" }}
            </span>
          </div>
          <div class="token-row">
            <span class="token-label">最后校验</span>
            <span class="token-time">{{ pythonToken.lastCheck }}</span>
          </div>
        </div>
        <button type="button" class="key-add-btn" @click="handleTokenAction('rotate')">轮换令牌</button>
      </div>
    </div>

    <!-- 提示词库 -->
    <div class="section-label">
      <span class="label-bar"></span>
      <b>提示词库</b>
      <small>系统提示词在线编辑，保存后 60 秒内对新的对话生效，无需重启服务</small>
    </div>
    <div class="prompt-card">
      <div class="prompt-card-head">
        <div>
          <h3 class="key-card-title">系统提示词</h3>
          <p class="key-card-desc">
            基础规则（base）决定人格与排版规范；领域侧重（intent_*）按识别到的意图追加；附加规则（extra）依次叠加，适合放临时禁令。停用即回落到代码内置默认值。
          </p>
        </div>
        <div class="prompt-card-actions">
          <el-button size="small" :loading="promptsLoading" @click="fetchPrompts">刷新</el-button>
          <el-button size="small" type="primary" @click="openPromptDialog(null)">+ 新增提示词</el-button>
        </div>
      </div>

      <p v-if="!prompts.length" class="list-empty">提示词库为空——对话将使用代码内置的默认提示词</p>
      <div v-else class="prompt-list">
        <div v-for="item in prompts" :key="item.id" class="prompt-row" :class="{ off: !item.enabled }">
          <div class="prompt-main">
            <div class="prompt-title-row">
              <span class="prompt-cat" :class="item.category">{{ categoryLabelOf(item.category) }}</span>
              <b class="prompt-title">{{ item.title }}</b>
              <code class="prompt-slug">{{ item.slug }}</code>
              <span v-if="item.builtin" class="prompt-badge">内置</span>
              <span v-if="!item.enabled" class="prompt-badge off">已停用</span>
            </div>
            <p class="prompt-preview">{{ item.content }}</p>
            <div class="prompt-meta">
              <span>{{ item.chars }} 字</span>
              <span v-if="item.updated_by">最后由 {{ item.updated_by }} 修改</span>
              <span>{{ formatTime(item.updated_at) }}</span>
            </div>
          </div>
          <div class="prompt-actions">
            <el-switch
              :model-value="item.enabled"
              size="small"
              :loading="promptSavingId === item.id"
              @change="togglePrompt(item)"
            />
            <button type="button" class="token-btn" @click="openPromptDialog(item)">编辑</button>
            <button
              type="button"
              class="token-btn danger"
              :disabled="item.builtin"
              :title="item.builtin ? '内置条目不可删除，可改为停用' : '删除该提示词'"
              @click="handleDeletePrompt(item)"
            >
              删除
            </button>
          </div>
        </div>
      </div>
    </div>

    <!-- API 余额变动记录 -->
    <div class="section-label">
      <span class="label-bar"></span>
      <b>API 余额记录</b>
      <small>密钥余额的变动历史，便于追踪消耗与充值</small>
    </div>
    <div class="balance-card">
      <div class="balance-card-head">
        <span class="balance-total">共 {{ balTotal }} 条变动</span>
        <el-button size="small" :disabled="!balTotal" @click="handleClearBalanceLogs">清空记录</el-button>
      </div>
      <div class="balance-log" v-loading="balLoading">
        <div class="balance-row balance-head-row">
          <span>时间</span><span>Key</span><span>类型</span><span>变动</span><span>余额</span><span>操作</span>
        </div>
        <p v-if="!balanceLogs.length" class="list-empty balance-empty">暂无余额变动记录</p>
        <div v-for="log in balanceLogs" :key="log.id" class="balance-row">
          <span class="bal-time">{{ formatTime(log.created_at) }}</span>
          <span class="bal-key">{{ log.provider }}</span>
          <span class="bal-type" :class="log.change_type">{{ changeTypeLabelOf(log.change_type) }}</span>
          <span class="bal-delta" :class="log.delta >= 0 ? 'positive' : 'negative'">{{ log.delta >= 0 ? '+' : '' }}¥{{ log.delta.toFixed(2) }}</span>
          <span class="bal-after">¥{{ log.balance_after.toFixed(2) }}</span>
          <span class="bal-actions">
            <button type="button" class="token-btn danger" title="删除该条记录" @click="handleDeleteBalanceLog(log)">删除</button>
          </span>
        </div>
      </div>
      <div class="card-pager">
        <el-pagination
          v-model:current-page="balPage"
          :page-size="balPageSize"
          :total="balTotal"
          layout="total, prev, pager, next"
          background
          @current-change="onBalPageChange"
        />
      </div>
    </div>

    <!-- 效果评估（全站反馈聚合） -->
    <div class="section-label">
      <span class="label-bar"></span>
      <b>效果评估</b>
      <small>学生对 AI 回答的点赞/点踩聚合，衡量回答质量与改进方向</small>
    </div>
    <FeedbackEvalPanel />

    <!-- 运行记录列表 -->
    <div class="section-label">
      <span class="label-bar"></span>
      <b>运行记录</b>
      <small>按时间倒序排列，点击查看详情与执行回放</small>
    </div>
    <div class="filter-bar">
      <el-select v-model="statusFilter" clearable placeholder="状态筛选" @change="reload">
        <el-option label="成功" value="success" />
        <el-option label="失败" value="failed" />
        <el-option label="运行中" value="running" />
      </el-select>
      <el-button size="small" :disabled="!total" @click="handleClearRuns">清空记录</el-button>
      <span class="filter-tip">共 {{ total }} 条运行记录</span>
    </div>

    <div v-loading="loading" class="monitor-layout">
      <aside class="run-list">
        <p v-if="!runs.length" class="list-empty">暂无运行记录</p>
        <button
          v-for="run in runs"
          :key="run.id"
          type="button"
          class="run-item"
          :class="{ active: current?.id === run.id }"
          @click="select(run)"
        >
          <div class="run-top">
            <span class="run-id">#{{ shortId(run.id) }}</span>
            <el-tag :type="statusTagType(run.status)" size="small" effect="light">
              {{ statusText(run.status) }}
            </el-tag>
          </div>
          <span class="run-intent">{{ run.intent || "未分类意图" }}</span>
          <div class="run-meta">
            <span>{{ run.user_name || "系统" }}</span>
            <span>{{ run.total_cost_ms }}ms</span>
            <span>{{ formatTime(run.created_at) }}</span>
          </div>
        </button>
      </aside>

      <div class="run-detail">
        <div v-if="!current" class="detail-empty">
          <el-empty
            :description="runs.length ? '从左侧选择一条运行记录' : '接入 AI 引擎后，运行记录会自动出现在这里'"
            :image-size="90"
          />
        </div>

        <template v-else>
          <!-- 运行详情与执行回放 -->
          <div class="detail-card">
            <div class="detail-head">
              <div>
                <h2>运行详情与执行回放</h2>
                <p class="detail-sub">
                  意图：{{ current.intent || "未分类" }} · 图谱版本：{{ current.graph_version || "—" }}
                </p>
              </div>
              <div class="replay-controls">
                <el-button-group>
                  <el-button
                    size="small"
                    :type="replayState === 'playing' ? 'primary' : 'default'"
                    :disabled="!current.events.length"
                    @click="toggleReplay"
                  >
                    <el-icon><VideoPause v-if="replayState === 'playing'" /><VideoPlay v-else /></el-icon>
                    {{ replayState === "playing" ? "暂停" : "播放" }}
                  </el-button>
                  <el-button
                    size="small"
                    :disabled="replayState === 'idle' && replayIndex < 0"
                    @click="resetReplay"
                  >
                    <el-icon><RefreshLeft /></el-icon>
                    重置
                  </el-button>
                </el-button-group>
                <el-button size="small" type="danger" plain @click="handleDeleteRun(current.id)">删除本条</el-button>
              </div>
            </div>
            <div class="detail-meta">
              <span><b>运行 ID：</b>{{ current.id }}</span>
              <span><b>发起人：</b>{{ current.user_name || "—" }}</span>
              <span><b>耗时：</b>{{ current.total_cost_ms }}ms</span>
              <span><b>Token：</b>{{ current.total_tokens }}</span>
              <span><b>开始时间：</b>{{ formatTime(current.created_at) }}</span>
            </div>
          </div>

          <!-- 执行拓扑 -->
          <div class="detail-card">
            <div class="card-title-row">
              <h3 class="card-title">执行拓扑</h3>
              <span class="card-tip">拖拽平移 · 滚轮缩放 · 节点可拖动</span>
            </div>
            <TraceGraph :nodes="traceNodes" :intent="current.intent || ''" :height="360" />
            <div class="node-path">
              <span class="path-label">节点路径</span>
              <code>{{ nodePath || "—" }}</code>
            </div>
            <p class="card-desc">执行拓扑分三层：意图识别负责路由，中间是四个意图分支（命中分支点亮），底层是本次真实执行的工具链——知识检索、联网搜索、院校库检索等节点按实际发生顺序动态接入，最后由装配提示词与生成回答收尾。</p>
          </div>

          <!-- 事件时间线（可收纳） -->
          <div class="detail-card">
            <button type="button" class="card-toggle" :aria-expanded="panels.events" @click="togglePanel('events')">
              <h3 class="card-title">事件时间线（{{ current.events.length }} 个关键事件）</h3>
              <span class="toggle-side">
                <span v-if="replayState !== 'idle'" class="replay-progress">
                  回放进度：{{ replayIndex + 1 }} / {{ current.events.length }}
                </span>
                <span class="toggle-hint">{{ panels.events ? "收起" : "展开" }}</span>
                <el-icon class="chev" :class="{ open: panels.events }"><ArrowDown /></el-icon>
              </span>
            </button>
            <div v-show="panels.events">
              <div v-if="current.events.length" class="event-timeline">
                <div
                  v-for="(event, index) in current.events"
                  :key="index"
                  class="event-item"
                  :class="{
                    failed: event.status === 'failed',
                    replaying: index === replayIndex,
                    replayed: replayState !== 'idle' && index < replayIndex
                  }"
                >
                  <div class="event-axis">
                    <i class="event-dot" :class="dotClassOf(event)" />
                    <i v-if="index < current.events.length - 1" class="event-line" />
                  </div>
                  <div class="event-card">
                    <div class="event-head">
                      <span class="event-node">{{ event.label || event.node }}</span>
                      <code class="event-id">#{{ index + 1 }}</code>
                      <span class="event-tag" :class="eventTypeOf(event).kind">{{ eventTypeOf(event).label }}</span>
                      <span v-if="event.cost_ms" class="event-cost">{{ fmtCost(event.cost_ms) }}</span>
                    </div>
                    <p v-if="event.detail" class="event-detail">{{ event.detail }}</p>
                  </div>
                </div>
              </div>
              <p v-else class="detail-empty-text">
                该运行没有写入节点事件（node_stats 为空）。引擎侧会按执行顺序写入
                意图识别 → 知识检索 → 装配提示词 → 生成回答 的节点事件，
                写入后这里与上方拓扑会同步点亮。
              </p>
            </div>
          </div>

          <!-- 原始数据（可收纳，默认收起） -->
          <div class="detail-card">
            <button type="button" class="card-toggle" :aria-expanded="panels.raw" @click="togglePanel('raw')">
              <h3 class="card-title">原始 node_stats</h3>
              <span class="toggle-side">
                <span class="toggle-hint">{{ panels.raw ? "收起" : "展开 JSON" }}</span>
                <el-icon class="chev" :class="{ open: panels.raw }"><ArrowDown /></el-icon>
              </span>
            </button>
            <div v-show="panels.raw">
              <p class="card-desc">引擎写入的原始 JSON 数据，包含各节点的耗时、token 消耗与路由详情。</p>
              <pre class="raw-json">{{ prettyStats }}</pre>
            </div>
          </div>
        </template>
      </div>
    </div>

    <!-- API Key 新增 / 编辑弹窗 -->
    <el-dialog
      v-model="keyDialog.visible"
      :title="keyDialog.mode === 'create' ? '添加 API Key' : `编辑 ${keyDialog.originalProvider}`"
      width="520px"
      top="10vh"
      @closed="resetKeyDialog"
    >
      <el-form label-width="76px" label-position="left" @submit.prevent>
        <el-form-item label="供应商">
          <el-input
            v-model="keyDialog.provider"
            maxlength="50"
            placeholder="如 DeepSeek / 火山豆包 / 硅基流动"
            @keyup.enter="saveKey"
          />
          <span class="dialog-tip dialog-tip-block">
            名称与运行配置匹配（DeepSeek / 硅基流动 / 火山豆包等）时，列表会自动标注用途：对话 / 向量化 / 联网搜索
          </span>
        </el-form-item>
        <el-form-item :label="keyDialog.mode === 'create' ? '密钥' : '新密钥'">
          <el-input
            v-model="keyDialog.fullKey"
            type="text"
            autocomplete="off"
            spellcheck="false"
            :placeholder="keyDialog.mode === 'create' ? '粘贴完整 API Key（sk-...）' : '留空则保持原密钥不变'"
            @keyup.enter="saveKey"
          />
          <span class="dialog-tip dialog-tip-block">
            {{ keyDialog.mode === "create" ? "保存后立即参与对话 / 向量化 / 联网搜索" : "填入新值才会替换；保存后立即生效" }}
          </span>
        </el-form-item>
        <el-form-item label="备注">
          <el-input
            v-model="keyDialog.remark"
            maxlength="200"
            placeholder="可选，如用途 / 申请人"
            @keyup.enter="saveKey"
          />
        </el-form-item>
      </el-form>
      <template #footer>
        <el-button @click="keyDialog.visible = false">取消</el-button>
        <el-button type="primary" :loading="keyDialog.saving" @click="saveKey">
          {{ keyDialog.mode === "create" ? "添加" : "保存并生效" }}
        </el-button>
      </template>
    </el-dialog>

    <!-- 提示词编辑弹窗 -->
    <el-dialog
      v-model="promptDialog.visible"
      :title="promptDialog.id ? '编辑提示词' : '新增提示词'"
      width="680px"
      top="6vh"
    >
      <el-form label-width="76px" label-position="left">
        <el-form-item label="标题">
          <el-input v-model="promptDialog.title" maxlength="60" show-word-limit placeholder="如：录取分数线口径" />
        </el-form-item>
        <el-form-item label="分类">
          <el-select v-model="promptDialog.category" :disabled="Boolean(promptDialog.id)">
            <el-option label="基础规则 base" value="base" />
            <el-option label="领域侧重 intent" value="intent" />
            <el-option label="附加规则 extra" value="extra" />
          </el-select>
          <span class="dialog-tip">{{ categoryHint }}</span>
        </el-form-item>
        <el-form-item v-if="!promptDialog.id" label="标识">
          <el-input v-model="promptDialog.slug" maxlength="40" placeholder="留空则由标题派生；领域侧重需以 intent_ 开头" />
        </el-form-item>
        <el-form-item label="内容">
          <el-input
            v-model="promptDialog.content"
            type="textarea"
            :rows="13"
            maxlength="8000"
            show-word-limit
            placeholder="写给模型看的规则文本"
          />
        </el-form-item>
        <el-form-item label="启用">
          <el-switch v-model="promptDialog.enabled" />
          <span class="dialog-tip">停用后不下发给 AI 服务，代码内置默认值重新生效</span>
        </el-form-item>
      </el-form>
      <template #footer>
        <el-button @click="promptDialog.visible = false">取消</el-button>
        <el-button type="primary" :loading="promptDialog.saving" @click="savePrompt">保存</el-button>
      </template>
    </el-dialog>

    <div class="pager">
      <el-pagination
        v-model:current-page="page"
        :page-size="pageSize"
        :total="total"
        layout="total, prev, pager, next"
        background
        @current-change="onPageChange"
      />
    </div>
  </div>
</template>

<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, reactive, ref, watch } from "vue";
import { ArrowDown, CopyDocument, Hide, Refresh, RefreshLeft, VideoPause, VideoPlay, View } from "@element-plus/icons-vue";
import { agentRunApi, type AgentRunDetail, type AgentRunItem, type AgentRunStats, type NodeEvent } from "@/api/admin/monitor.ts";
import { apiKeyApi, type ApiKey, type ApiKeySlot, type BalanceLog } from "@/api/admin/apiKeys.ts";
import { promptApi, type PromptCategory, type PromptTemplate } from "@/api/admin/prompts.ts";
import TraceGraph from "@/views/ai/components/TraceGraph.vue";
import AdminHero from "@/components/admin/AdminHero.vue";
import AdminStat from "@/components/admin/AdminStat.vue";
import FeedbackEvalPanel from "@/components/admin/FeedbackEvalPanel.vue";
import type { TraceNode } from "@/api/ai.ts";
import { ElMessage, ElMessageBox } from "element-plus";

const loading = ref(false);

// ---------- Key 与 Token 管理 ----------
const apiKeys = ref<ApiKey[]>([]);
/** 三个运行时密钥槽位（对话 / 向量化 / 联网搜索），未配置也恒定显示 */
const keySlots = ref<ApiKeySlot[]>([]);
const balanceLogs = ref<BalanceLog[]>([]);
const pythonToken = ref({
  masked: "—",
  configured: false,
  active: false,
  reachable: false,
  lastCheck: "—",
});

// ---------- 密钥查看 / 复制 ----------
/** id → 已展开的明文密钥；只存在于当前页面内存，60 秒后自动收起 */
const revealedKeys = ref<Record<string, string>>({});
const revealTimers = new Map<string, number>();

const clearRevealTimer = (id: string): void => {
  const timer = revealTimers.get(id);
  if (timer !== undefined) {
    window.clearTimeout(timer);
    revealTimers.delete(id);
  }
};

const maskKey = (id: string): void => {
  clearRevealTimer(id);
  if (revealedKeys.value[id] === undefined) return;
  const next = { ...revealedKeys.value };
  delete next[id];
  revealedKeys.value = next;
};

/** 视线离开 60 秒自动收起，减少旁人看到明文的机会 */
const scheduleMask = (id: string): void => {
  clearRevealTimer(id);
  const timer = window.setTimeout(() => maskKey(id), 60_000);
  revealTimers.set(id, timer);
};

const toggleReveal = async (k: ApiKey): Promise<void> => {
  if (revealedKeys.value[k.id]) {
    maskKey(k.id);
    return;
  }
  try {
    const secret = await apiKeyApi.reveal(k.id);
    revealedKeys.value = { ...revealedKeys.value, [k.id]: secret.key };
    scheduleMask(k.id);
  } catch (error) {
    ElMessage.error(error instanceof Error ? error.message : "获取密钥失败");
  }
};

/** 复制到剪贴板；非安全上下文（http 局域网 IP）退化为临时 textarea + execCommand */
const copyText = async (text: string): Promise<boolean> => {
  try {
    await navigator.clipboard.writeText(text);
    return true;
  } catch {
    try {
      const area = document.createElement("textarea");
      area.value = text;
      area.style.position = "fixed";
      area.style.opacity = "0";
      document.body.appendChild(area);
      area.select();
      const ok = document.execCommand("copy");
      document.body.removeChild(area);
      return ok;
    } catch {
      return false;
    }
  }
};

const copyKey = async (k: ApiKey): Promise<void> => {
  const value = revealedKeys.value[k.id];
  if (!value) return;
  const ok = await copyText(value);
  if (ok) ElMessage.success(`已复制 ${k.provider} 的密钥`);
  else ElMessage.error("复制失败，请手动选中文本复制");
  scheduleMask(k.id);
};

// ---------- 新增 / 编辑弹窗 ----------
const keyDialog = reactive({
  visible: false,
  mode: "create" as "create" | "edit",
  id: "",
  originalProvider: "",
  provider: "",
  fullKey: "",
  remark: "",
  saving: false,
});

const resetKeyDialog = (): void => {
  keyDialog.id = "";
  keyDialog.originalProvider = "";
  keyDialog.provider = "";
  keyDialog.fullKey = "";
  keyDialog.remark = "";
  keyDialog.saving = false;
};

const openCreateKeyDialog = (): void => {
  resetKeyDialog();
  keyDialog.mode = "create";
  keyDialog.visible = true;
};

const openEditKeyDialog = (k: ApiKey): void => {
  resetKeyDialog();
  keyDialog.mode = "edit";
  keyDialog.id = k.id;
  keyDialog.originalProvider = k.provider;
  keyDialog.provider = k.provider;
  keyDialog.remark = k.remark ?? "";
  keyDialog.visible = true;
};

const saveKey = async (): Promise<void> => {
  const provider = keyDialog.provider.trim();
  const fullKey = keyDialog.fullKey.trim();
  const remark = keyDialog.remark.trim();
  if (!provider) {
    ElMessage.warning("请填写供应商名称");
    return;
  }
  if (keyDialog.mode === "create" && !fullKey) {
    ElMessage.warning("请粘贴完整的 API Key");
    return;
  }
  keyDialog.saving = true;
  try {
    if (keyDialog.mode === "create") {
      await apiKeyApi.create({ provider, full_key: fullKey, remark: remark || undefined });
      ElMessage.success("API Key 已添加，立即生效");
    } else {
      await apiKeyApi.update(keyDialog.id, {
        provider,
        // 留空表示不改密钥：只提交有值的字段
        ...(fullKey ? { full_key: fullKey } : {}),
        remark
      });
      ElMessage.success("已保存，新密钥立即生效");
      // 改过密钥后已展开的明文作废，避免显示旧值
      if (fullKey) maskKey(keyDialog.id);
    }
    keyDialog.visible = false;
    await fetchApiKeys();
  } catch (error) {
    ElMessage.error(error instanceof Error ? error.message : "保存失败");
  } finally {
    keyDialog.saving = false;
  }
};

/** 已知无法查询余额的供应商（本次会话内不再重复请求）。 */
const unsupportedProviders = new Set<string>();
/** 自动补查余额进行中，避免 onMounted 与手动刷新并发。 */
let syncingBalance = false;

/** 余额单元格悬浮说明：为什么是「未查询」。 */
const balanceHintOf = (k: ApiKey): string => {
  if (unsupportedProviders.has(k.provider)) {
    return `${k.provider} 未提供余额查询接口，请到供应商控制台查看`;
  }
  return "尚未查询过余额，点右侧「刷新」获取";
};

const statusLabelOf = (status: string): string =>
  ({ active: "正常", error: "异常", exhausted: "余额不足" })[status] ?? status;

/** 用途标签配色：与后端 usage_labels 返回的三类一一对应 */
const usageClassOf = (usage: string): string =>
  ({ 对话: "chat", 向量化: "embed", 联网搜索: "search" })[usage] ?? "none";

const changeTypeLabelOf = (type: string): string =>
  ({ consume: "消耗", recharge: "充值", alert: "余额告警" })[type] ?? type;

const handleKeyAction = async (k: ApiKey, action: string): Promise<void> => {
  if (action === "refresh") {
    try {
      const result = await apiKeyApi.refresh(k.id);
      if (result.warning) {
        unsupportedProviders.add(k.provider);
        ElMessage.warning(result.warning);
      } else {
        unsupportedProviders.delete(k.provider);
        ElMessage.success(`${k.provider} 余额已刷新：¥${result.key.balance.toFixed(2)}`);
      }
      await Promise.all([fetchApiKeys(), fetchBalanceLogs()]);
    } catch {
      ElMessage.error("刷新失败，请稍后重试");
    }
  } else if (action === "edit") {
    openEditKeyDialog(k);
  }
};

const handleAddKey = (): void => {
  openCreateKeyDialog();
};

const handleDeleteKey = async (k: ApiKey): Promise<void> => {
  try {
    await ElMessageBox.confirm(`确定删除 ${k.provider} 的密钥吗？删除后立即停止使用。`, "删除确认", {
      confirmButtonText: "删除",
      cancelButtonText: "取消",
      type: "warning",
    });
    await apiKeyApi.delete(k.id);
    maskKey(k.id);
    ElMessage.success("已删除，立即生效");
    await fetchApiKeys();
  } catch {
    // 用户取消
  }
};

const handleTokenAction = async (action: string): Promise<void> => {
  if (action === "copy") {
    // 页面只持有脱敏值，完整令牌在部署环境的 .env 里
    try {
      await navigator.clipboard.writeText(pythonToken.value.masked);
    } catch {
      // 非安全上下文（http + 非 localhost）下剪贴板不可用
    }
    ElMessage.success("已复制脱敏令牌；完整值见 .env 的 INTERNAL_TOKEN");
    return;
  }
  ElMessage.info("轮换：修改 .env 的 INTERNAL_TOKEN，然后 docker compose up -d backend ai");
};

/** 读取内网令牌真实状态（脱敏 + AI 服务连通性）。 */
const fetchInternalToken = async (): Promise<void> => {
  try {
    const info = await apiKeyApi.internalToken();
    pythonToken.value = {
      masked: info.masked || "—",
      configured: info.configured,
      active: info.active,
      reachable: info.ai_service_reachable,
      lastCheck: formatTime(info.last_checked_at),
    };
  } catch {
    // 读取失败保留占位
  }
};

/**
 * 首次进入补查余额：只对「从未查询过」的 Key 发一次请求。
 *
 * 供应商没有余额接口时 `balance_checked_at` 会一直为空，靠
 * `unsupportedProviders` 记住后本次会话不再重试，避免每次进页面都打一次外网。
 */
const syncUnknownBalances = async (): Promise<void> => {
  if (syncingBalance) return;
  const pending = apiKeys.value.filter(
    (k) => !k.balance_checked_at && !unsupportedProviders.has(k.provider)
  );
  if (!pending.length) return;
  syncingBalance = true;
  try {
    for (const k of pending) {
      try {
        const result = await apiKeyApi.refresh(k.id);
        if (result.warning) unsupportedProviders.add(k.provider);
      } catch {
        // 单个失败不影响其他 Key
      }
    }
    apiKeys.value = await apiKeyApi.list();
    await fetchBalanceLogs();
  } finally {
    syncingBalance = false;
  }
};

const fetchApiKeys = async (): Promise<void> => {
  try {
    const [keys, slots] = await Promise.all([apiKeyApi.list(), apiKeyApi.slots()]);
    apiKeys.value = keys;
    keySlots.value = slots;
  } catch {
    // 列表失败保留上一次数据
  }
};

/** 对槽位填/换 Key：已有记录则直接编辑它，否则打开新建弹窗并预填标准供应商名 */
const handleSlotFill = (slot: ApiKeySlot): void => {
  const existing = slot.provider
    ? apiKeys.value.find((k) => k.provider === slot.provider)
    : undefined;
  if (existing) {
    openEditKeyDialog(existing);
    return;
  }
  openCreateKeyDialog();
  keyDialog.provider = slot.provider_hint;
  keyDialog.remark = `${slot.usage}密钥`;
};

const fetchBalanceLogs = async (): Promise<void> => {
  balLoading.value = true;
  try {
    const data = await apiKeyApi.balanceLogs({ page: balPage.value, page_size: balPageSize });
    balanceLogs.value = data.items;
    balTotal.value = data.total;
  } catch {
    // 列表失败保留上一次数据
  } finally {
    balLoading.value = false;
  }
};

// ---------- 余额记录分页 / 删除 / 清空 ----------
const balLoading = ref(false);
const balPage = ref(1);
const balPageSize = 8;
const balTotal = ref(0);

const onBalPageChange = async (value: number): Promise<void> => {
  balPage.value = value;
  await fetchBalanceLogs();
};

const handleDeleteBalanceLog = async (log: BalanceLog): Promise<void> => {
  try {
    await ElMessageBox.confirm(
      `删除 ${log.provider} 的一条余额变动记录？该操作只清理日志，不影响密钥余额。`,
      "删除记录",
      { type: "warning", confirmButtonText: "删除", cancelButtonText: "取消" }
    );
  } catch {
    return;
  }
  try {
    await apiKeyApi.deleteBalanceLog(log.id);
    ElMessage.success("已删除");
    // 当前页删空后回退一页
    if (balanceLogs.value.length === 1 && balPage.value > 1) balPage.value -= 1;
    await fetchBalanceLogs();
  } catch (error) {
    ElMessage.error(error instanceof Error ? error.message : "删除失败");
  }
};

const handleClearBalanceLogs = async (): Promise<void> => {
  try {
    await ElMessageBox.confirm(
      `确定清空全部 ${balTotal.value} 条余额变动记录？清空后无法恢复，密钥当前余额不受影响。`,
      "清空余额记录",
      { type: "warning", confirmButtonText: "清空", cancelButtonText: "取消" }
    );
  } catch {
    return;
  }
  try {
    const { deleted } = await apiKeyApi.clearBalanceLogs();
    ElMessage.success(`已清空 ${deleted} 条记录`);
    balPage.value = 1;
    await fetchBalanceLogs();
  } catch (error) {
    ElMessage.error(error instanceof Error ? error.message : "清空失败");
  }
};
const runs = ref<AgentRunItem[]>([]);
const total = ref(0);
const page = ref(1);
const pageSize = 10;
const statusFilter = ref("");
const stats = ref<AgentRunStats>({
  total: 0,
  success: 0,
  failed: 0,
  running: 0,
  avg_cost_ms: 0,
  total_tokens: 0,
  intents: [],
  engine_configured: false
});
const current = ref<AgentRunDetail | null>(null);

// ---------- 执行回放 ----------
const replayState = ref<"idle" | "playing" | "paused">("idle");
const replayIndex = ref(-1);
let replayTimer: ReturnType<typeof setInterval> | null = null;
const REPLAY_TICK = 600;

const clearReplayTimer = () => {
  if (replayTimer !== null) {
    clearInterval(replayTimer);
    replayTimer = null;
  }
};

const startReplay = () => {
  if (!current.value?.events.length) return;
  if (replayState.value === "playing") return;
  if (replayIndex.value < 0 || replayIndex.value >= current.value.events.length - 1) {
    replayIndex.value = -1;
  }
  replayState.value = "playing";
  clearReplayTimer();
  replayTimer = setInterval(() => {
    if (replayIndex.value < current.value!.events.length - 1) {
      replayIndex.value += 1;
    } else {
      clearReplayTimer();
      replayState.value = "idle";
    }
  }, REPLAY_TICK);
};

const pauseReplay = () => {
  replayState.value = "paused";
  clearReplayTimer();
};

const toggleReplay = () => {
  if (replayState.value === "playing") pauseReplay();
  else startReplay();
};

const resetReplay = () => {
  clearReplayTimer();
  replayState.value = "idle";
  replayIndex.value = -1;
};

watch(current, () => resetReplay());
onBeforeUnmount(() => {
  clearReplayTimer();
  // 离开页面时清掉明文与自动收起定时器
  revealTimers.forEach((timer) => window.clearTimeout(timer));
  revealTimers.clear();
  revealedKeys.value = {};
});

// ---------- 事件类型映射 ----------
type EventKind = "router" | "tool" | "toolback" | "card" | "start" | "failed" | "end" | "info";

const eventTypeOf = (event: NodeEvent): { label: string; kind: EventKind } => {
  const detail = event.detail || "";
  if (detail.includes("路由") || detail.includes("route:")) return { label: "路由决策", kind: "router" };
  if (detail.includes("工具调用") || detail.includes("调用工具")) return { label: "工具调用", kind: "tool" };
  if (detail.includes("工具返回") || detail.includes("返回")) return { label: "工具返回", kind: "toolback" };
  if (detail.includes("卡片")) return { label: "结构化卡片", kind: "card" };
  if (event.status === "start") return { label: "节点开始", kind: "start" };
  if (event.status === "failed") return { label: "节点失败", kind: "failed" };
  if (event.status === "end") return { label: "节点完成", kind: "end" };
  return { label: "事件", kind: "info" };
};

/** 时间线轴上状态点的颜色类 */
const dotClassOf = (event: NodeEvent): string => eventTypeOf(event).kind;

/** 耗时格式化：1000ms 以上显示秒，保留两位小数 */
const fmtCost = (ms: number): string =>
  ms >= 1000 ? `${(ms / 1000).toFixed(2)}s` : `${ms}ms`;

const statusText = (status: string): string =>
  ({ running: "运行中", success: "成功", failed: "失败" })[status] ?? status;

const statusTagType = (status: string): "success" | "danger" | "warning" =>
  status === "success" ? "success" : status === "failed" ? "danger" : "warning";

const shortId = (id: string): string => id.slice(0, 8);

const formatTime = (value: string | null): string => {
  if (!value) return "—";
  return value.replace("T", " ").slice(0, 16);
};

/** 事件映射为拓扑节点（与实时轨迹同一套组件） */
const traceNodes = computed<TraceNode[]>(() =>
  (current.value?.events ?? []).map((event) => ({
    node: event.node,
    // 优先用引擎写入的中文节点名，缺失时交给 TraceGraph 内置映射兜底
    label: event.label || "",
    status: (event.status === "failed" ? "error" : event.status) as TraceNode["status"],
    elapsed_ms: event.cost_ms,
    detail: event.detail ? { reason: event.detail } : undefined
  }))
);

/** 节点路径：按事件出现顺序去重 */
const nodePath = computed<string>(() => {
  const seen: string[] = [];
  for (const event of current.value?.events ?? []) {
    if (!seen.includes(event.node)) seen.push(event.node);
  }
  return seen.join(" → ");
});

const prettyStats = computed(() => {
  if (!current.value) return "";
  try {
    return JSON.stringify(current.value.node_stats, null, 2);
  } catch {
    return String(current.value.node_stats);
  }
});

const fetchStats = async (): Promise<void> => {
  try {
    stats.value = await agentRunApi.stats();
  } catch {
    // 统计失败保留上一次数字
  }
};

const fetchList = async (): Promise<void> => {
  loading.value = true;
  try {
    const data = await agentRunApi.list({
      status: statusFilter.value || undefined,
      page: page.value,
      page_size: pageSize
    });
    runs.value = data.items;
    total.value = data.total;
    if (!current.value || !data.items.some((i) => i.id === current.value?.id)) {
      const first = data.items[0];
      if (first) await select(first);
      else current.value = null;
    }
  } finally {
    loading.value = false;
  }
};

const reload = async (): Promise<void> => {
  page.value = 1;
  await Promise.all([fetchList(), fetchStats()]);
};

const onPageChange = async (value: number): Promise<void> => {
  page.value = value;
  await fetchList();
};

const select = async (run: AgentRunItem): Promise<void> => {
  try {
    current.value = await agentRunApi.get(run.id);
  } catch {
    // 详情失败时退化为列表数据，至少能看到概要
    current.value = { ...run, events: [], node_stats: null };
  }
};

// ---------- 运行记录删除 / 清空 ----------
const handleDeleteRun = async (id: string): Promise<void> => {
  try {
    await ElMessageBox.confirm(
      "删除这条运行记录？只清理监控数据，不影响会话与聊天消息。",
      "删除运行记录",
      { type: "warning", confirmButtonText: "删除", cancelButtonText: "取消" }
    );
  } catch {
    return;
  }
  try {
    await agentRunApi.delete(id);
    ElMessage.success("已删除");
    current.value = null;
    // 当前页删空后回退一页
    if (runs.value.length === 1 && page.value > 1) page.value -= 1;
    await fetchList();
  } catch (error) {
    ElMessage.error(error instanceof Error ? error.message : "删除失败");
  }
};

const handleClearRuns = async (): Promise<void> => {
  const scoped = Boolean(statusFilter.value);
  try {
    await ElMessageBox.confirm(
      scoped
        ? `确定清空当前筛选（${statusText(statusFilter.value)}）的全部运行记录？清空后无法恢复。`
        : "确定清空全部运行记录？清空后无法恢复，统计概览会同步归零。",
      "清空运行记录",
      { type: "warning", confirmButtonText: "清空", cancelButtonText: "取消" }
    );
  } catch {
    return;
  }
  try {
    const { deleted } = await agentRunApi.clear(statusFilter.value || undefined);
    ElMessage.success(`已清空 ${deleted} 条记录`);
    current.value = null;
    page.value = 1;
    await Promise.all([fetchList(), fetchStats()]);
  } catch (error) {
    ElMessage.error(error instanceof Error ? error.message : "清空失败");
  }
};

// ---------- 提示词库 ----------
const prompts = ref<PromptTemplate[]>([]);
const promptsLoading = ref(false);
const promptSavingId = ref("");
let promptSaving = false;

const CATEGORY_LABELS: Record<PromptCategory, string> = {
  base: "基础",
  intent: "领域",
  extra: "附加"
};

const categoryLabelOf = (category: string): string =>
  CATEGORY_LABELS[category as PromptCategory] ?? category;

const promptDialog = ref({
  visible: false,
  saving: false,
  id: "",
  slug: "",
  title: "",
  category: "extra" as PromptCategory,
  content: "",
  enabled: true
});

/** 分类说明随选择变化：避免新增时选错类别导致规则不生效。 */
const categoryHint = computed(() => {
  switch (promptDialog.value.category) {
    case "base":
      return "基础规则全局只有一条生效，会替换现有默认规则";
    case "intent":
      return "标识需以 intent_ 开头（如 intent_study），按意图替换侧重说明";
    default:
      return "附加规则按排序叠加在基础规则之后，适合临时禁令";
  }
});

const fetchPrompts = async (): Promise<void> => {
  promptsLoading.value = true;
  try {
    prompts.value = await promptApi.list();
  } catch {
    // 列表失败保留上一次数据
  } finally {
    promptsLoading.value = false;
  }
};

const openPromptDialog = (item: PromptTemplate | null): void => {
  promptDialog.value = item
    ? {
        visible: true,
        saving: false,
        id: item.id,
        slug: item.slug,
        title: item.title,
        category: item.category,
        content: item.content,
        enabled: item.enabled
      }
    : {
        visible: true,
        saving: false,
        id: "",
        slug: "",
        title: "",
        category: "extra",
        content: "",
        enabled: true
      };
};

const savePrompt = async (): Promise<void> => {
  if (promptSaving) return;
  const form = promptDialog.value;
  if (!form.title.trim() || !form.content.trim()) {
    ElMessage.warning("标题与内容都不能为空");
    return;
  }
  promptSaving = true;
  form.saving = true;
  try {
    if (form.id) {
      await promptApi.update(form.id, {
        title: form.title,
        content: form.content,
        enabled: form.enabled
      });
      ElMessage.success("已保存，60 秒内对新对话生效");
    } else {
      await promptApi.create({
        slug: form.slug.trim() || undefined,
        title: form.title,
        category: form.category,
        content: form.content,
        enabled: form.enabled
      });
      ElMessage.success("已新增，60 秒内对新对话生效");
    }
    form.visible = false;
    await fetchPrompts();
  } catch (error) {
    ElMessage.error(error instanceof Error ? error.message : "保存失败");
  } finally {
    promptSaving = false;
    form.saving = false;
  }
};

const togglePrompt = async (item: PromptTemplate): Promise<void> => {
  promptSavingId.value = item.id;
  try {
    const updated = await promptApi.update(item.id, { enabled: !item.enabled });
    const index = prompts.value.findIndex((p) => p.id === item.id);
    if (index >= 0) prompts.value[index] = updated;
    ElMessage.success(updated.enabled ? "已启用" : "已停用，回落到内置默认值");
  } catch (error) {
    ElMessage.error(error instanceof Error ? error.message : "操作失败");
  } finally {
    promptSavingId.value = "";
  }
};

const handleDeletePrompt = async (item: PromptTemplate): Promise<void> => {
  try {
    await ElMessageBox.confirm(
      `删除「${item.title}」后无法恢复，确定继续？`,
      "删除提示词",
      { type: "warning", confirmButtonText: "删除", cancelButtonText: "取消" }
    );
  } catch {
    return;
  }
  try {
    await promptApi.remove(item.id);
    ElMessage.success("已删除");
    await fetchPrompts();
  } catch (error) {
    ElMessage.error(error instanceof Error ? error.message : "删除失败");
  }
};

// ---------- 可收纳卡片 ----------
type PanelKey = "events" | "raw";
const PANEL_STORAGE_KEY = "monitor.panels.v2";

/** 默认：两张次要卡片都收起，让首屏只剩核心指标，需要时再展开。 */
const panels = ref<Record<PanelKey, boolean>>({ events: false, raw: false });

const loadPanels = (): void => {
  try {
    const saved = localStorage.getItem(PANEL_STORAGE_KEY);
    if (!saved) return;
    const parsed = JSON.parse(saved) as Partial<Record<PanelKey, boolean>>;
    panels.value = {
      events: parsed.events ?? false,
      raw: parsed.raw ?? false
    };
  } catch {
    // 本地存储不可用（隐私模式）时用默认值，不影响功能
  }
};

const togglePanel = (key: PanelKey): void => {
  panels.value = { ...panels.value, [key]: !panels.value[key] };
  try {
    localStorage.setItem(PANEL_STORAGE_KEY, JSON.stringify(panels.value));
  } catch {
    // 写入失败只影响偏好记忆
  }
};

onMounted(async () => {
  loadPanels();
  await Promise.all([
    reload(),
    fetchApiKeys(),
    fetchBalanceLogs(),
    fetchInternalToken(),
    fetchPrompts()
  ]);
  await syncUnknownBalances();
});
</script>

<style lang="scss" scoped>
/* 区块标题 */
.section-label {
  display: flex;
  align-items: baseline;
  gap: 8px;
  margin-top: 4px;
  .label-bar { width: 3px; height: 16px; border-radius: 2px; background: var(--el-color-primary); align-self: center; }
  b { font-size: 15px; font-weight: 700; color: var(--el-text-color-primary); }
  small { font-size: 12px; color: var(--el-text-color-secondary); }
}

.filter-bar { display: flex; align-items: center; gap: 12px; padding: 12px 16px; background: color-mix(in srgb, var(--el-bg-color) 76%, transparent);
  border: 1px solid color-mix(in srgb, var(--el-border-color) 45%, transparent);
  border-radius: 20px;
  box-shadow:
    0 1px 2px rgba(16, 24, 40, 0.03),
    0 18px 40px -28px rgba(16, 24, 40, 0.24);
  backdrop-filter: saturate(180%) blur(18px); }
.filter-tip { margin-left: auto; font-size: 12px; color: var(--el-text-color-secondary); }
.monitor-layout { display: grid; grid-template-columns: 300px 1fr; gap: 12px; align-items: start; }
.run-list { display: flex; flex-direction: column; gap: 6px; padding: 10px; background: color-mix(in srgb, var(--el-bg-color) 76%, transparent);
  border: 1px solid color-mix(in srgb, var(--el-border-color) 45%, transparent);
  border-radius: 20px;
  box-shadow:
    0 1px 2px rgba(16, 24, 40, 0.03),
    0 18px 40px -28px rgba(16, 24, 40, 0.24);
  backdrop-filter: saturate(180%) blur(18px); max-height: 70vh; overflow-y: auto; }
.list-empty { margin: 8px 4px; font-size: 12px; color: var(--el-text-color-secondary); }
.run-item { display: flex; flex-direction: column; gap: 4px; padding: 10px 12px; text-align: left; background: transparent; border: 1px solid transparent; border-radius: 10px; cursor: pointer; transition: background 0.15s, border-color 0.15s; &:hover { background: var(--el-fill-color-light); } &.active { background: var(--el-color-primary-light-9); border-color: var(--el-color-primary-light-7); } }
.run-top { display: flex; align-items: center; justify-content: space-between; gap: 8px; }
.run-id { font-family: ui-monospace, SFMono-Regular, Menlo, monospace; font-size: 12px; color: var(--el-color-primary); }
.run-intent { font-size: 13px; font-weight: 600; color: var(--el-text-color-primary); }
.run-meta { display: flex; justify-content: space-between; font-size: 11px; color: var(--el-text-color-secondary); }
.run-detail { display: flex; flex-direction: column; gap: 12px; }
.detail-card { padding: 16px; background: color-mix(in srgb, var(--el-bg-color) 76%, transparent);
  border: 1px solid color-mix(in srgb, var(--el-border-color) 45%, transparent);
  border-radius: 20px;
  box-shadow:
    0 1px 2px rgba(16, 24, 40, 0.03),
    0 18px 40px -28px rgba(16, 24, 40, 0.24);
  backdrop-filter: saturate(180%) blur(18px); }
.detail-empty { padding: 40px 16px; background: color-mix(in srgb, var(--el-bg-color) 76%, transparent);
  border: 1px solid color-mix(in srgb, var(--el-border-color) 45%, transparent);
  border-radius: 20px;
  box-shadow:
    0 1px 2px rgba(16, 24, 40, 0.03),
    0 18px 40px -28px rgba(16, 24, 40, 0.24);
  backdrop-filter: saturate(180%) blur(18px); }
.detail-head { display: flex; align-items: flex-start; justify-content: space-between; gap: 12px; h2 { margin: 0; font-size: 17px; font-weight: 700; color: var(--el-text-color-primary); } }
.detail-sub { margin: 6px 0 0; font-size: 13px; color: var(--el-text-color-secondary); }
.detail-meta { display: flex; flex-wrap: wrap; gap: 16px; margin-top: 12px; font-size: 12px; color: var(--el-text-color-secondary); b { color: var(--el-text-color-primary); font-weight: 600; } }
.card-title { margin: 0 0 10px; font-size: 14px; font-weight: 600; color: var(--el-text-color-primary); }
.card-title-row { display: flex; align-items: baseline; justify-content: space-between; gap: 12px; .card-title { margin: 0 0 10px; } }
.card-tip { font-size: 11.5px; color: var(--el-text-color-secondary); }
.card-desc { margin: 8px 0 0; font-size: 12px; line-height: 1.6; color: var(--el-text-color-secondary); }
.node-path { display: flex; align-items: center; gap: 10px; margin-top: 10px; padding: 9px 12px; background: var(--el-fill-color-lighter); border-radius: 10px; .path-label { flex: none; font-size: 12px; color: var(--el-text-color-secondary); } code { font-size: 12.5px; color: var(--el-text-color-regular); font-family: ui-monospace, SFMono-Regular, Menlo, monospace; word-break: break-all; } }

/* 回放控制 */
.replay-controls { display: flex; align-items: center; flex-shrink: 0; }
.replay-progress { font-size: 12px; color: var(--el-color-primary); font-weight: 600; }

/* 事件时间线（垂直轴 + 状态点 + 事件卡片） */
.event-timeline { display: flex; flex-direction: column; }
.event-item {
  display: flex; gap: 12px;
  transition: opacity 0.25s ease;
  &.failed .event-card { border-left-color: var(--el-color-danger); }
  &.replayed { opacity: 0.55; }
  &.replaying {
    .event-card {
      border-left-color: var(--el-color-primary);
      background: color-mix(in srgb, var(--el-color-primary) 7%, var(--el-bg-color));
      box-shadow: 0 2px 14px -6px color-mix(in srgb, var(--el-color-primary) 45%, transparent);
      transform: translateX(2px);
    }
    .event-dot { box-shadow: 0 0 0 4px color-mix(in srgb, var(--el-color-primary) 18%, transparent); }
  }
}
.event-axis {
  display: flex; flex-direction: column; align-items: center; flex: none; width: 12px;
  padding: 14px 0 2px;
}
.event-dot {
  width: 9px; height: 9px; border-radius: 50%; flex: none;
  background: var(--el-border-color);
  transition: background 0.2s ease, box-shadow 0.2s ease;
  &.router { background: var(--el-color-warning); }
  &.tool { background: var(--el-color-primary); }
  &.toolback { background: var(--el-color-success); }
  &.card { background: var(--el-color-info); }
  &.start { background: var(--el-color-primary); }
  &.end { background: var(--el-color-success); }
  &.failed { background: var(--el-color-danger); }
}
.event-line { flex: 1; width: 2px; margin-top: 3px; border-radius: 2px; background: var(--el-border-color-lighter); }
.event-card {
  flex: 1; min-width: 0; margin-bottom: 8px; padding: 10px 14px;
  background: var(--el-fill-color-lighter); border: 1px solid var(--el-border-color-lighter);
  border-left: 3px solid var(--el-border-color); border-radius: 10px;
  transition: background 0.25s ease, border-left-color 0.25s ease, box-shadow 0.25s ease, transform 0.25s ease;
}
.event-head { display: flex; align-items: center; gap: 8px; flex-wrap: wrap; }
.event-node { font-size: 13px; font-weight: 600; color: var(--el-text-color-primary); }
.event-id { font-size: 11px; color: var(--el-text-color-placeholder); font-family: ui-monospace, SFMono-Regular, Menlo, monospace; }
.event-tag {
  padding: 1px 8px; border-radius: 999px; font-size: 11px; font-weight: 600; line-height: 1.7;
  &.router { color: var(--el-color-warning); background: var(--el-color-warning-light-9); }
  &.tool { color: var(--el-color-primary); background: var(--el-color-primary-light-9); }
  &.toolback { color: var(--el-color-success); background: var(--el-color-success-light-9); }
  &.card { color: var(--el-color-info); background: var(--el-color-info-light-9); }
  &.start { color: var(--el-color-primary); background: var(--el-color-primary-light-9); }
  &.end { color: var(--el-color-success); background: var(--el-color-success-light-9); }
  &.failed { color: var(--el-color-danger); background: var(--el-color-danger-light-9); }
  &.info { color: var(--el-text-color-secondary); background: var(--el-fill-color); }
}
.event-cost { margin-left: auto; font-size: 12px; color: var(--el-text-color-secondary); font-variant-numeric: tabular-nums; }
.event-detail { margin: 5px 0 0; font-size: 12px; line-height: 1.6; color: var(--el-text-color-regular); word-break: break-all; }
.detail-empty-text { margin: 0; font-size: 13px; line-height: 1.7; color: var(--el-text-color-secondary); }
.raw-json { margin: 0; padding: 12px; max-height: 240px; overflow: auto; font-size: 12px; line-height: 1.6; color: var(--el-text-color-regular); background: var(--el-fill-color-lighter); border-radius: 10px; }
.pager { display: flex; justify-content: flex-end; }

/* ---------- Key 与 Token 管理 ---------- */
.key-mgmt-grid {
  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: 12px;
}
.key-card {
  padding: 16px 18px;
  background: color-mix(in srgb, var(--el-bg-color) 76%, transparent);
  border: 1px solid color-mix(in srgb, var(--el-border-color) 45%, transparent);
  border-radius: 20px;
  box-shadow:
    0 1px 2px rgba(16, 24, 40, 0.03),
    0 18px 40px -28px rgba(16, 24, 40, 0.24);
  backdrop-filter: saturate(180%) blur(18px);
}
.key-card-title { margin: 0 0 4px; font-size: 15px; font-weight: 600; color: var(--el-text-color-primary); }
.key-card-desc { margin: 0 0 12px; font-size: 12px; color: var(--el-text-color-secondary); }
.key-card-note { margin-top: -6px; font-size: 11px; line-height: 1.5; color: var(--el-text-color-placeholder); }

.key-table { display: flex; flex-direction: column; gap: 0; }
.slot-strip { display: grid; grid-template-columns: repeat(3, 1fr); gap: 8px; margin-bottom: 10px; }
.slot-card {
  display: flex; flex-direction: column; gap: 4px; padding: 9px 11px;
  border: 1px solid var(--el-border-color-lighter); border-radius: 10px; background: var(--el-fill-color-lighter);
  &.filled { border-color: var(--el-color-success-light-5); background: var(--el-color-success-light-9); }
}
.slot-head { display: flex; align-items: center; justify-content: space-between; gap: 6px; }
.slot-state { font-size: 10.5px; font-weight: 700; white-space: nowrap;
  &.ok { color: var(--el-color-success); }
  &.missing { color: var(--el-color-danger); }
}
.slot-provider { font-size: 13px; font-weight: 600; color: var(--el-text-color-primary); }
.slot-url { font-size: 10.5px; color: var(--el-text-color-placeholder); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
.slot-key { font-size: 11px; color: var(--el-text-color-secondary); }
.slot-btn {
  margin-top: 2px; padding: 4px 0; border-radius: 7px; font-size: 11.5px; font-weight: 600; cursor: pointer;
  border: 1px solid var(--el-border-color); background: transparent; color: var(--el-text-color-regular);
  &:hover { border-color: var(--el-color-primary); color: var(--el-color-primary); }
  &.primary { background: var(--el-color-primary); border-color: var(--el-color-primary); color: #fff;
    &:hover { opacity: 0.88; color: #fff; } }
}
.key-row {
  display: grid;
  grid-template-columns: 1fr 1.2fr 0.8fr 0.8fr 0.8fr;
  gap: 8px;
  padding: 8px 0;
  font-size: 12.5px;
  align-items: center;
  border-bottom: 1px solid var(--el-border-color-lighter);
  &:last-child { border-bottom: 0; }
}
.key-head-row {
  font-size: 11.5px;
  font-weight: 600;
  color: var(--el-text-color-secondary);
  border-bottom: 1px solid var(--el-border-color);
}
.key-provider { display: flex; align-items: flex-start; gap: 5px; font-weight: 500; color: var(--el-text-color-primary); }
.provider-main { display: flex; flex-direction: column; gap: 3px; min-width: 0; }
.provider-name { font-weight: 500; color: var(--el-text-color-primary); }
.usage-tags { display: flex; flex-wrap: wrap; gap: 4px; }
.usage-tag {
  padding: 0 6px; border-radius: 5px; font-size: 10.5px; font-weight: 600; line-height: 1.7; font-style: normal;
  &.chat { color: var(--el-color-primary); background: var(--el-color-primary-light-9); }
  &.embed { color: var(--el-color-success); background: var(--el-color-success-light-9); }
  &.search { color: var(--el-color-warning); background: var(--el-color-warning-light-9); }
  &.none { color: var(--el-text-color-placeholder); background: var(--el-fill-color); font-weight: 500; cursor: help; }
}
.provider-dot {
  width: 7px; height: 7px; border-radius: 50%; flex-shrink: 0;
  &.active { background: var(--el-color-success); }
  &.error { background: var(--el-color-danger); }
  &.exhausted { background: var(--el-color-warning); }
}
.key-secret { display: flex; align-items: center; gap: 4px; min-width: 0; }
.secret-text {
  font-family: ui-monospace, monospace;
  color: var(--el-text-color-secondary);
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;

  &.revealed {
    color: var(--el-color-primary);
    white-space: normal;
    word-break: break-all;
    line-height: 1.4;
  }
}
.secret-btn {
  display: inline-grid;
  place-items: center;
  flex: none;
  width: 22px;
  height: 22px;
  padding: 0;
  border: 0;
  border-radius: 6px;
  background: transparent;
  color: var(--el-text-color-secondary);
  font-size: 14px;
  cursor: pointer;
  transition: color 0.16s ease, background 0.16s ease;

  &:hover {
    color: var(--el-color-primary);
    background: color-mix(in srgb, var(--el-color-primary) 10%, transparent);
  }
}
.key-status {
  font-size: 11.5px; font-weight: 500;
  &.active { color: var(--el-color-success); }
  &.error { color: var(--el-color-danger); }
  &.exhausted { color: var(--el-color-warning); }
}
.key-balance {
  font-variant-numeric: tabular-nums; font-weight: 600; color: var(--el-text-color-primary);
  &.low { color: var(--el-color-danger); }
  /* 未查询：弱化为次要文字，避免误读成「余额 0 元」 */
  &.unknown { font-weight: 500; color: var(--el-text-color-placeholder); cursor: help; }
}
.key-actions { display: flex; gap: 4px; }
.key-actions button {
  padding: 2px 8px; border: 1px solid var(--el-border-color-light); border-radius: 5px;
  background: var(--el-bg-color); color: var(--el-text-color-secondary); font: inherit; font-size: 11px; cursor: pointer;
  &:hover { color: var(--el-color-primary); border-color: var(--el-color-primary); }
  &.danger { color: var(--el-color-danger); &:hover { border-color: var(--el-color-danger); } }
}
.key-add-btn {
  margin-top: 10px; width: 100%; padding: 7px; border: 1px dashed var(--el-border-color);
  border-radius: 10px; background: transparent; color: var(--el-text-color-secondary);
  font: inherit; font-size: 13px; cursor: pointer; transition: all 0.15s;
  &:hover { color: var(--el-color-primary); border-color: var(--el-color-primary); }
}

/* Python Token */
.token-info { display: flex; flex-direction: column; gap: 8px; }
.token-row { display: flex; align-items: center; gap: 8px; font-size: 13px; }
.token-label { width: 72px; color: var(--el-text-color-secondary); flex-shrink: 0; }
.token-value { font-family: ui-monospace, monospace; color: var(--el-text-color-primary); flex: 1; }
.token-status {
  font-size: 12px; font-weight: 500;
  &.active { color: var(--el-color-success); }
  &.inactive { color: var(--el-text-color-secondary); }
}
.token-time { color: var(--el-text-color-secondary); font-size: 12px; }
.token-btn {
  padding: 3px 10px; border: 1px solid var(--el-border-color-light); border-radius: 6px;
  background: var(--el-bg-color); color: var(--el-text-color-secondary); font: inherit; font-size: 12px; cursor: pointer;
  &:hover { color: var(--el-color-primary); border-color: var(--el-color-primary); }
}

/* 可收纳卡片头 */
.card-toggle {
  display: flex; align-items: center; justify-content: space-between; gap: 12px;
  width: 100%; padding: 0; border: 0; background: transparent; font: inherit;
  cursor: pointer; text-align: left;
  .card-title { margin: 0; }
  &:hover .toggle-hint { color: var(--el-color-primary); }
}
.toggle-side { display: flex; align-items: center; gap: 10px; flex-shrink: 0; }
.toggle-hint { font-size: 11.5px; color: var(--el-text-color-placeholder); transition: color 0.2s ease; }
.chev { font-size: 13px; color: var(--el-text-color-placeholder); transition: transform 0.22s ease; &.open { transform: rotate(180deg); } }
.card-toggle + div { margin-top: 10px; }

/* 提示词库 */
.prompt-card {
  padding: 16px 18px;
  background: color-mix(in srgb, var(--el-bg-color) 76%, transparent);
  border: 1px solid color-mix(in srgb, var(--el-border-color) 45%, transparent);
  border-radius: 20px;
  box-shadow:
    0 1px 2px rgba(16, 24, 40, 0.03),
    0 18px 40px -28px rgba(16, 24, 40, 0.24);
  backdrop-filter: saturate(180%) blur(18px);
}
.prompt-card-head { display: flex; align-items: flex-start; justify-content: space-between; gap: 16px; margin-bottom: 4px; }
.prompt-card-actions { display: flex; gap: 8px; flex-shrink: 0; }
.prompt-list { display: flex; flex-direction: column; gap: 8px; margin-top: 10px; }
.prompt-row {
  display: flex; align-items: flex-start; justify-content: space-between; gap: 14px;
  padding: 11px 13px; border: 1px solid var(--el-border-color-lighter); border-radius: 12px;
  background: var(--el-fill-color-blank);
  transition: border-color 0.2s ease, background 0.2s ease;
  &:hover { border-color: var(--el-border-color); }
  &.off { background: var(--el-fill-color-lighter); .prompt-preview, .prompt-title { opacity: 0.62; } }
}
.prompt-main { min-width: 0; flex: 1; }
.prompt-title-row { display: flex; align-items: center; flex-wrap: wrap; gap: 8px; }
.prompt-title { font-size: 13.5px; font-weight: 600; color: var(--el-text-color-primary); }
.prompt-cat {
  padding: 1px 7px; border-radius: 5px; font-size: 11px; font-weight: 600; line-height: 1.6;
  &.base { color: var(--el-color-danger); background: var(--el-color-danger-light-9); }
  &.intent { color: var(--el-color-primary); background: var(--el-color-primary-light-9); }
  &.extra { color: var(--el-color-success); background: var(--el-color-success-light-9); }
}
.prompt-slug { font-size: 11.5px; color: var(--el-text-color-placeholder); font-family: ui-monospace, monospace; }
.prompt-badge {
  padding: 0 6px; border-radius: 5px; font-size: 10.5px; line-height: 1.7;
  color: var(--el-text-color-secondary); background: var(--el-fill-color); border: 1px solid var(--el-border-color-lighter);
  &.off { color: var(--el-color-warning); border-color: var(--el-color-warning-light-5); background: var(--el-color-warning-light-9); }
}
.prompt-preview {
  margin: 6px 0 0; font-size: 12px; line-height: 1.65; color: var(--el-text-color-secondary);
  display: -webkit-box; -webkit-line-clamp: 2; line-clamp: 2; -webkit-box-orient: vertical; overflow: hidden;
}
.prompt-meta { display: flex; gap: 12px; margin-top: 6px; font-size: 11px; color: var(--el-text-color-placeholder); }
.prompt-actions { display: flex; align-items: center; gap: 6px; flex-shrink: 0; padding-top: 2px; }
.token-btn.danger:hover { color: var(--el-color-danger); border-color: var(--el-color-danger); }
.token-btn:disabled { opacity: 0.45; cursor: not-allowed; &:hover { color: var(--el-text-color-secondary); border-color: var(--el-border-color-light); } }
.dialog-tip { margin-left: 10px; font-size: 11.5px; color: var(--el-text-color-placeholder); }
.dialog-tip-block { display: block; margin: 4px 0 0; line-height: 1.5; }

/* 余额记录 */
.balance-card {
  background: var(--el-bg-color);
  border: 1px solid var(--el-border-color-light);
  border-radius: 14px;
  overflow: hidden;
}
.balance-card-head {
  display: flex; align-items: center; justify-content: space-between; gap: 12px;
  padding: 12px 18px;
  border-bottom: 1px solid var(--el-border-color-lighter);
}
.balance-total { font-size: 12.5px; color: var(--el-text-color-secondary); }
.balance-log { min-height: 60px; }
.balance-empty { padding: 14px 18px; }
.balance-row {
  display: grid;
  grid-template-columns: 0.9fr 1fr 0.7fr 0.8fr 0.8fr 0.5fr;
  gap: 8px;
  padding: 9px 18px;
  font-size: 12.5px;
  align-items: center;
  border-bottom: 1px solid var(--el-border-color-lighter);
  &:last-child { border-bottom: 0; }
}
.balance-head-row {
  font-size: 11.5px; font-weight: 600; color: var(--el-text-color-secondary);
  background: var(--el-fill-color-lighter);
  border-bottom: 1px solid var(--el-border-color);
}
.card-pager { display: flex; justify-content: flex-end; padding: 10px 14px; }
.bal-actions { display: flex; justify-content: flex-end; }
.bal-time { color: var(--el-text-color-secondary); font-variant-numeric: tabular-nums; }
.bal-key { font-weight: 500; color: var(--el-text-color-primary); }
.bal-type {
  font-size: 11.5px; font-weight: 500;
  &.consume { color: var(--el-text-color-secondary); }
  &.recharge { color: var(--el-color-success); }
  &.alert { color: var(--el-color-warning); }
}
.bal-delta {
  font-variant-numeric: tabular-nums; font-weight: 600;
  &.positive { color: var(--el-color-success); }
  &.negative { color: var(--el-color-danger); }
}
.bal-after { font-variant-numeric: tabular-nums; color: var(--el-text-color-primary); }

@media (max-width: 900px) {
  .key-mgmt-grid { grid-template-columns: 1fr; }
  .slot-strip { grid-template-columns: 1fr; }
  .key-row { grid-template-columns: 1fr 1fr; font-size: 11.5px; }
  .key-head-row { display: none; }
  .balance-row { grid-template-columns: 1fr 1fr; font-size: 11.5px; }
  .balance-head-row { display: none; }
  .bal-actions { justify-content: flex-start; }
}
</style>
