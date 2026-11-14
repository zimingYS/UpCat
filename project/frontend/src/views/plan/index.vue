<template>
  <div class="admin-shell is-flow">
    <AdminHero :title="$t('views.portal.plan.title')" :subtitle="$t('views.portal.plan.subtitle')">
      <template #actions>
        <el-button type="primary" :icon="Plus" @click="openTarget()">{{ $t("views.portal.plan.addTarget") }}</el-button>
      </template>
    </AdminHero>

    <!-- 基准条：把「凭什么这么分档」写在明面上 -->
    <div class="baseline-bar" :class="{ muted: !baseRank }">
      <el-icon class="bb-icon"><Odometer /></el-icon>
      <span class="bb-title">{{ baseRank ? $t("views.portal.plan.baselineTitle") : $t("views.portal.plan.baselineNone") }}</span>
      <span class="bb-main">{{ baselineText }}</span>
      <span v-if="baseRank" class="bb-cuts">{{ cutText }}</span>
      <button type="button" class="tc-link bb-action" @click="openBaseline">
        {{ baseRank ? $t("views.portal.plan.baselineAdjust") : $t("views.portal.plan.baselineSet") }}
      </button>
    </div>

    <!-- 冲 / 稳 / 保 三档分层：一张大卡内三列独立布局，目标多的那一列在自己列内滚动 -->
    <section ref="tierCardRef" v-loading="loading" class="tier-card">
      <div class="tier-grid">
        <div v-for="col in tierColumns" :key="col.key" class="tier-col">
          <header class="tier-head">
            <span class="tier-name" :class="col.key">{{ col.label }}</span>
            <b class="tier-count">{{ col.items.length }}</b>
            <span class="tier-sub">{{ col.sub }}</span>
          </header>
          <div class="tier-list" :style="tierListStyle">
            <article
              v-for="tg in col.items"
              :key="tg.id"
              class="target-card"
              :class="{ selected: tg.id === selectedId, current: isCurrent(tg) }"
              @click="selectTarget(tg)"
            >
              <span v-if="isCurrent(tg)" class="tc-flag">{{ $t("views.portal.plan.currentBadge") }}</span>
              <div class="tc-head">
                <img v-if="instOf(tg)?.logo_url" :src="instOf(tg)?.logo_url ?? undefined" class="tc-logo" alt="" />
                <span v-else class="tc-logo tc-logo-fallback">{{ (tg.institution_name || kindLabel(tg.kind)).slice(0, 1) }}</span>
                <span class="tc-school">{{ tg.institution_name || kindLabel(tg.kind) }}</span>
                <span v-if="levelBadge(tg)" class="tc-badge">{{ levelBadge(tg) }}</span>
              </div>
              <p class="tc-major">{{ tg.major_name || $t("views.portal.plan.noMajor") }} · {{ kindLabel(tg.kind) }}</p>
              <p class="tc-rankline">
                <span class="tc-rank">{{ $t("views.portal.plan.rankValue", { n: fmtRank(instOf(tg)?.min_rank) }) }}</span>
                <span v-if="rankDelta(tg)" class="tc-delta">{{ rankDelta(tg) }}</span>
              </p>
              <p class="tc-status">
                <i class="dot" :class="tg.status"></i>{{ statusLabel(tg.status) }}
                <template v-if="isCurrent(tg)"> · {{ $t("views.portal.plan.checkinCount", { n: checkins.length }) }}</template>
                <template v-else-if="planOf(tg)"> · {{ $t("views.portal.plan.planReadyTag") }}</template>
                <template v-else> · {{ $t("views.portal.plan.noPlanTag") }}</template>
              </p>
              <p v-if="tg.note" class="tc-note">{{ tg.note }}</p>
              <div class="tc-foot" @click.stop>
                <button type="button" class="tc-link primary" @click="generateFor(tg)">
                  {{ planOf(tg) ? $t("views.portal.plan.regen") : $t("views.portal.plan.generate") }}
                </button>
                <button type="button" class="tc-link" @click="openTarget(tg)">{{ $t("views.portal.plan.edit") }}</button>
                <el-dropdown trigger="click" @command="(v: string) => changeStatus(tg, v)">
                  <button type="button" class="tc-link" :disabled="savingId === tg.id">
                    {{ statusLabel(tg.status) }} ▾
                  </button>
                  <template #dropdown>
                    <el-dropdown-menu>
                      <el-dropdown-item
                        v-for="s in STATUSES"
                        :key="s"
                        :command="s"
                        :disabled="s === tg.status"
                      >{{ statusLabel(s) }}</el-dropdown-item>
                    </el-dropdown-menu>
                  </template>
                </el-dropdown>
                <span v-if="tg.locked" class="tc-locked" :title="$t('views.portal.plan.lockedTip')"><el-icon><Lock /></el-icon></span>
                <button type="button" class="tc-link danger" @click="removeTarget(tg)">{{ $t("common.btn.delete") }}</button>
              </div>
            </article>
            <div v-if="!loading && !col.items.length" class="tier-empty">{{ $t("views.portal.plan.tierEmpty") }}</div>
          </div>
        </div>
      </div>
    </section>
    <!-- 无法分层的目标（求职 / 海外院校）：同样是可操作的卡片，只是不参与冲稳保 -->
    <section v-if="pendingTargets.length" class="pending-strip">
      <div class="ps-head">
        <span class="ps-title">{{ $t("views.portal.plan.pendingTitle") }}</span>
        <b class="ps-count">{{ pendingTargets.length }}</b>
        <span class="ps-tip">{{ $t("views.portal.plan.pendingTip") }}</span>
      </div>
      <div class="ps-grid">
        <article
          v-for="tg in pendingTargets"
          :key="tg.id"
          class="target-card"
          :class="{ selected: tg.id === selectedId, current: isCurrent(tg) }"
          @click="selectTarget(tg)"
        >
          <span v-if="isCurrent(tg)" class="tc-flag">{{ $t("views.portal.plan.currentBadge") }}</span>
          <div class="tc-head">
            <img v-if="instOf(tg)?.logo_url" :src="instOf(tg)?.logo_url ?? undefined" class="tc-logo" alt="" />
            <span v-else class="tc-logo tc-logo-fallback">{{ (tg.institution_name || kindLabel(tg.kind)).slice(0, 1) }}</span>
            <span class="tc-school">{{ tg.institution_name || kindLabel(tg.kind) }}</span>
            <span v-if="levelBadge(tg)" class="tc-badge">{{ levelBadge(tg) }}</span>
          </div>
          <p class="tc-major">{{ tg.major_name || $t("views.portal.plan.noMajor") }} · {{ kindLabel(tg.kind) }}</p>
          <p class="tc-status">
            <i class="dot" :class="tg.status"></i>{{ statusLabel(tg.status) }}
            <template v-if="isCurrent(tg)"> · {{ $t("views.portal.plan.checkinCount", { n: checkins.length }) }}</template>
            <template v-else-if="planOf(tg)"> · {{ $t("views.portal.plan.planReadyTag") }}</template>
            <template v-else> · {{ $t("views.portal.plan.noPlanTag") }}</template>
          </p>
          <p class="tc-why">{{ pendingReason(tg) }}</p>
          <p v-if="tg.note" class="tc-note">{{ tg.note }}</p>
          <div class="tc-foot" @click.stop>
            <button type="button" class="tc-link primary" @click="generateFor(tg)">
              {{ planOf(tg) ? $t("views.portal.plan.regen") : $t("views.portal.plan.generate") }}
            </button>
            <button type="button" class="tc-link" @click="openTarget(tg)">{{ $t("views.portal.plan.edit") }}</button>
            <el-dropdown trigger="click" @command="(v: string) => changeStatus(tg, v)">
              <button type="button" class="tc-link" :disabled="savingId === tg.id">
                {{ statusLabel(tg.status) }} ▾
              </button>
              <template #dropdown>
                <el-dropdown-menu>
                  <el-dropdown-item
                    v-for="s in STATUSES"
                    :key="s"
                    :command="s"
                    :disabled="s === tg.status"
                  >{{ statusLabel(s) }}</el-dropdown-item>
                </el-dropdown-menu>
              </template>
            </el-dropdown>
            <button type="button" class="tc-link danger" @click="removeTarget(tg)">{{ $t("common.btn.delete") }}</button>
          </div>
        </article>
      </div>
    </section>

    <div class="plan-layout">
      <!-- AI 规划方案：真实三步 + 打字机写入；卡体高度与右侧对齐，内容超高滚动 -->
      <section class="plan-section plan-main" :style="planMainStyle">
        <header>
          <h3>{{ $t("views.portal.plan.aiScheme") }}</h3>
          <span class="plan-tip">{{ headerTip }}</span>
        </header>

        <div class="plan-scroll">
        <ol v-if="generating || typing" class="gen-steps" :class="{ running: generating }">
          <li v-for="(s, i) in stepItems" :key="s.key" :class="{ done: i < stepDone, active: i === stepDone && generating }">
            <i class="s-dot"></i>{{ s.label }}
          </li>
        </ol>

        <div v-if="generating" class="gen-stream">
          <p class="gen-status"><span class="spin"></span>{{ $t("views.portal.plan.genRunning") }}</p>
          <div class="gen-actions">
            <span class="gen-elapsed">{{ elapsed }}s</span>
            <button type="button" class="ghost-btn" @click="abortGenerate">
              <el-icon><VideoPause /></el-icon>{{ $t("views.portal.plan.stopGen") }}
            </button>
          </div>
        </div>

        <div v-else-if="!plan" class="plan-empty">
          <p>{{ targets.length ? $t("views.portal.plan.noPlan") : $t("views.portal.plan.emptyTargets") }}</p>
          <button v-if="!targets.length" type="button" class="primary-btn" @click="openTarget()">
            <el-icon><Plus /></el-icon>{{ $t("views.portal.plan.addTarget") }}
          </button>
          <button
            v-else
            type="button"
            class="primary-btn"
            :disabled="!selectedTarget"
            @click="selectedTarget && generateFor(selectedTarget)"
          >
            <el-icon><MagicStick /></el-icon>{{ $t("views.portal.plan.genNow") }}
          </button>
        </div>

        <template v-else>
          <div class="plan-meta">
            <span>{{ $t("views.portal.plan.version", { by: plan.generated_by === "ai" ? "AI" : $t("views.portal.plan.manual") }) }}</span>
            <button type="button" v-if="selectedTarget" class="tc-link" @click="generateFor(selectedTarget)">
              {{ $t("views.portal.plan.regen") }}
            </button>
          </div>
          <h4 class="plan-title">
            {{ shown("title") }}<span v-if="cursorKey === 'title'" class="caret"></span>
          </h4>
          <div class="timeline">
            <div v-for="(ph, i) in plan.phases" :key="i" v-show="visible(`pt${i}`)" class="tl-item">
              <div class="tl-dot" :class="{ done: i === 0 }"></div>
              <div class="tl-body">
                <div class="tl-head">
                  <span class="tl-phase">{{ shown(`pt${i}`) }}<span v-if="cursorKey === `pt${i}`" class="caret"></span></span>
                  <span v-if="ph.weeks" class="tl-time">{{ shown(`pw${i}`) }}<span v-if="cursorKey === `pw${i}`" class="caret"></span></span>
                </div>
                <p v-if="ph.focus && visible(`pf${i}`)" class="tl-desc">
                  {{ shown(`pf${i}`) }}<span v-if="cursorKey === `pf${i}`" class="caret"></span>
                </p>
                <ul v-if="ph.tasks?.length" class="tl-tasks">
                  <li v-for="(tk, j) in ph.tasks" v-show="visible(`tk${i}-${j}`)" :key="j">
                    {{ shown(`tk${i}-${j}`) }}<span v-if="cursorKey === `tk${i}-${j}`" class="caret"></span>
                  </li>
                </ul>
              </div>
            </div>
          </div>
          <div v-if="plan.advice?.length" v-show="visible('advice')" class="advice">
            <h4>{{ $t("views.portal.plan.adviceTitle") }}</h4>
            <ul>
              <li v-for="(a, i) in plan.advice" v-show="visible(`adv${i}`)" :key="i">
                {{ shown(`adv${i}`) }}<span v-if="cursorKey === `adv${i}`" class="caret"></span>
              </li>
            </ul>
          </div>

          <div v-if="typing" class="typing-bar">
            <span class="spin"></span>
            <span>{{ $t("views.portal.plan.typingHint") }}</span>
            <button type="button" class="tc-link primary" @click="skipTyping">{{ $t("views.portal.plan.skipTyping") }}</button>
          </div>
        </template>
        </div>
      </section>

      <!-- 备考跟踪 + 模拟成绩趋势 -->
      <aside ref="sideRef" class="plan-side">
        <article class="plan-section">
          <header>
            <h3>{{ $t("views.portal.plan.checkin") }}</h3>
            <span v-if="trackingReady" class="plan-tip">{{ $t("views.portal.plan.trackingWeek", { w: weekCount }) }}</span>
          </header>
          <p v-if="trackingReady && plan" class="tracking-sub">
            {{ $t("views.portal.plan.trackingTarget", { s: boundTargetText || planTargetText }) }}
          </p>
          <template v-if="trackingReady">
            <div class="kpi-row">
              <div class="kpi">
                <b>{{ streak }}</b>
                <span>{{ $t("views.portal.plan.kpiStreak") }}</span>
              </div>
              <div class="kpi">
                <b>{{ weekCount }}</b>
                <span>{{ $t("views.portal.plan.kpiWeek") }}</span>
              </div>
              <div class="kpi">
                <b>{{ totalHours }}</b>
                <span>{{ $t("views.portal.plan.kpiHours") }}</span>
              </div>
            </div>
            <div class="cal-head" aria-hidden="true">
              <span v-for="(w, k) in WEEK_LABELS" :key="k">{{ w }}</span>
            </div>
            <div class="checkin-grid">
              <button
                v-for="d in calendar"
                :key="d.date"
                type="button"
                class="checkin-cell"
                :class="{ done: d.done, today: d.today }"
                :title="cellTitle(d)"
                @click="cellClick(d)"
              >{{ d.day }}</button>
            </div>
            <p class="cal-legend">{{ $t("views.portal.plan.calLegend") }}</p>
            <button type="button" class="ghost-btn wide" :class="{ highlighted: !checkedToday }" @click="openCheckin(today(), true)">
              <el-icon><Calendar /></el-icon>
              {{ checkedToday ? $t("views.portal.plan.editToday") : $t("views.portal.plan.checkinToday") }}
            </button>
            <p v-if="todaySummary" class="today-summary">{{ todaySummary }}</p>
            <template v-if="checkinGroups.length">
              <p class="ck-title">{{ $t("views.portal.plan.recentCheckins") }}</p>
              <ul class="ck-list">
                <li v-for="g in checkinGroups.slice(0, 5)" :key="g.date">
                  <span class="ck-date">{{ g.date.slice(5) }}</span>
                  <span class="ck-key" :title="g.tasks.join('；')">{{ g.tasks.join("、") }}</span>
                  <span v-if="g.score" class="ck-score">{{ $t("views.portal.plan.scoreTag", { n: fmtScore(g.score) }) }}</span>
                  <span class="ck-min">{{ fmtMinutes(g.minutes) }}</span>
                </li>
              </ul>
            </template>
            <p v-else class="mini-empty">{{ $t("views.portal.plan.noCheckin") }}</p>
          </template>
          <div v-else class="gate-empty">
            <el-icon class="gate-icon"><Folder /></el-icon>
            <p>{{ $t("views.portal.plan.trackingLocked") }}</p>
          </div>
        </article>

        <article class="plan-section">
          <header>
            <h3>{{ $t("views.portal.plan.scoreTrend") }}</h3>
          </header>
          <ChartCard v-if="trendReady" :option="scoreOption" height="170px" />
          <div v-else class="gate-empty">
            <el-icon class="gate-icon"><TrendCharts /></el-icon>
            <p>{{ $t("views.portal.plan.trendLocked", { need: 2 - scoredByDay.length }) }}</p>
            <p class="gate-sub">{{ $t("views.portal.plan.trendHow") }}</p>
          </div>
        </article>
      </aside>
    </div>

    <!-- 目标弹窗 -->
    <el-dialog v-model="dialogVisible" :title="editing ? $t('views.portal.plan.updateTargetTitle') : $t('views.portal.plan.addTargetTitle')" width="460px" append-to-body>
      <p class="dlg-hint">{{ $t("views.portal.plan.dlgStepHint") }}</p>
      <el-form label-position="top" class="target-form">
        <el-form-item :label="$t('views.portal.plan.kindLabel')">
          <el-radio-group v-model="form.kind" :disabled="!!editing" class="kind-group" @change="onKindChange">
            <el-radio-button v-for="k in KINDS" :key="k" :value="k">{{ kindLabel(k) }}</el-radio-button>
          </el-radio-group>
          <p class="field-hint">{{ $t("views.portal.plan.kindHint") }}</p>
        </el-form-item>
        <template v-if="form.kind !== 'job'">
          <el-form-item :label="$t('views.portal.plan.schoolLabel')">
            <el-select
              v-model="form.institution_id"
              class="full"
              filterable
              remote
              clearable
              :disabled="!!editing"
              :remote-method="searchSchool"
              :loading="schoolLoading"
              :placeholder="$t('views.portal.plan.schoolPh')"
              @change="onSchoolChange"
            >
              <el-option v-for="s in schoolOptions" :key="s.id" :label="s.name" :value="s.id" />
            </el-select>
            <p v-if="schoolHint" class="field-hint" :class="{ warn: schoolHintWarn }">{{ schoolHint }}</p>
          </el-form-item>
          <el-form-item :label="$t('views.portal.plan.majorLabel')">
            <el-select
              v-model="form.major_id"
              class="full"
              clearable
              :disabled="!!editing || !form.institution_id"
              :placeholder="form.institution_id ? $t('views.portal.plan.majorPh') : $t('views.portal.plan.majorNeedSchool')"
            >
              <el-option v-for="m in majorOptions" :key="m.id" :label="m.name" :value="m.id" />
            </el-select>
          </el-form-item>
        </template>
        <p v-else class="field-hint job-hint">{{ $t("views.portal.plan.jobNoSchool") }}</p>
        <el-form-item :label="$t('views.portal.plan.noteLabel')">
          <el-input v-model="form.note" type="textarea" :rows="2" maxlength="200" show-word-limit :placeholder="$t('views.portal.plan.notePh')" />
        </el-form-item>
        <p v-if="editing" class="field-hint">{{ $t("views.portal.plan.editLockedHint") }}</p>
      </el-form>
      <template #footer>
        <el-button
          v-if="editing"
          size="small"
          type="danger"
          plain
          class="del-btn"
          :loading="saving"
          @click="removeTarget(editing)"
        >{{ $t("common.btn.delete") }}</el-button>
        <el-button size="small" @click="dialogVisible = false">{{ $t("common.btn.cancel") }}</el-button>
        <el-button size="small" type="primary" :loading="saving" @click="submitTarget">{{ $t("common.btn.save") }}</el-button>
      </template>
    </el-dialog>

    <!-- 基准弹窗 -->
    <el-dialog v-model="baselineDialog" :title="$t('views.portal.plan.baselineDialogTitle')" width="400px" append-to-body>
      <el-form label-position="top" class="target-form">
        <el-form-item :label="$t('views.portal.plan.baselineScoreLabel')">
          <el-input-number v-model="blForm.score" :min="0" :max="500" :step="5" controls-position="right" class="full" :placeholder="$t('views.portal.plan.baselineScorePh')" />
        </el-form-item>
        <el-form-item :label="$t('views.portal.plan.baselineRankLabel')">
          <el-input-number v-model="blForm.rank" :min="1" :max="1000000" :step="100" controls-position="right" class="full" :placeholder="$t('views.portal.plan.baselineRankPh')" />
        </el-form-item>
        <p class="bl-hint">{{ baselineHint }}</p>
      </el-form>
      <template #footer>
        <el-button v-if="baseRank" size="small" text type="danger" @click="clearBaseline">{{ $t("views.portal.plan.baselineClear") }}</el-button>
        <el-button size="small" @click="baselineDialog = false">{{ $t("common.btn.cancel") }}</el-button>
        <el-button size="small" type="primary" :loading="saving" @click="submitBaseline">{{ $t("common.btn.save") }}</el-button>
      </template>
    </el-dialog>

    <!-- 打卡弹窗 -->
    <el-dialog v-model="checkinVisible" :title="$t('views.portal.plan.checkinTitle', { d: ckDateLabel })" width="420px" append-to-body>
      <p class="dlg-hint">{{ $t("views.portal.plan.checkinDlgHint") }}</p>
      <el-form label-position="top" class="target-form">
        <el-form-item :label="$t('views.portal.plan.checkinTaskLabel')">
          <el-select v-model="ck.task_key" class="full" filterable allow-create default-first-option :placeholder="$t('views.portal.plan.taskPh')">
            <el-option v-for="tk in taskOptions" :key="tk" :label="tk" :value="tk" />
          </el-select>
          <div v-if="taskQuickPicks.length" class="chip-row">
            <button
              v-for="tk in taskQuickPicks"
              :key="tk"
              type="button"
              class="chip"
              :class="{ active: ck.task_key === tk }"
              @click="ck.task_key = tk"
            >{{ tk }}</button>
          </div>
        </el-form-item>
        <el-form-item :label="$t('views.portal.plan.minutesLabel')">
          <el-input-number v-model="ck.minutes" :min="1" :max="1440" :step="15" controls-position="right" class="full" />
          <div class="chip-row">
            <button
              v-for="m in [30, 60, 90, 120, 180]"
              :key="m"
              type="button"
              class="chip"
              :class="{ active: ck.minutes === m }"
              @click="ck.minutes = m"
            >{{ m }}{{ $t("views.portal.plan.minUnit") }}</button>
          </div>
        </el-form-item>
        <el-form-item>
          <template #label>
            <span class="label-with-check">
              <el-checkbox v-model="ck.isMock" class="mock-check">{{ $t("views.portal.plan.mockCheck") }}</el-checkbox>
            </span>
          </template>
          <template v-if="ck.isMock">
            <el-input-number v-model="ck.mock_score" :min="0" :max="500" :step="5" controls-position="right" class="full" :placeholder="$t('views.portal.plan.mockScoreLabel')" />
            <p class="field-hint">{{ $t("views.portal.plan.mockHint") }}</p>
          </template>
          <p v-else class="field-hint">{{ $t("views.portal.plan.mockHintOff") }}</p>
        </el-form-item>
        <el-form-item :label="$t('views.portal.plan.noteLabel')">
          <el-input v-model="ck.note" maxlength="200" :placeholder="$t('views.portal.plan.notePh')" />
        </el-form-item>
      </el-form>
      <p v-if="editingDateExists" class="field-hint edit-hint">{{ $t("views.portal.plan.checkinExists") }}</p>
      <template #footer>
        <el-button size="small" @click="checkinVisible = false">{{ $t("common.btn.cancel") }}</el-button>
        <el-button size="small" type="primary" :loading="saving" @click="submitCheckin">{{ $t("common.btn.save") }}</el-button>
      </template>
    </el-dialog>
  </div>
</template>

<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, onMounted, reactive, ref, watch } from "vue";
import { useI18n } from "vue-i18n";
import { Calendar, Folder, Lock, MagicStick, Odometer, Plus, TrendCharts, VideoPause } from "@element-plus/icons-vue";
import { ElMessage, ElMessageBox } from "element-plus";
import AdminHero from "@/components/admin/AdminHero.vue";
import * as echarts from "echarts";
import ChartCard from "@/components/ChartCard.vue";
import {
  createPlanTargetApi,
  deletePlanTargetApi,
  generatePlanApi,
  getCurrentPlanApi,
  getPlanBaselineApi,
  getPlanTargetsApi,
  updatePlanBaselineApi,
  upsertCheckinApi,
  updatePlanTargetApi,
  type PlanBaseline,
  type PlanCheckin,
  type StudyPlan,
  type StudyTarget
} from "@/api/plan.ts";
import { institutionApi, type InstitutionDetail, type InstitutionSummary, type MajorSummary } from "@/api/school.ts";

const { t } = useI18n();

const KINDS = ["kaoyan", "baoyan", "liuxue", "job"] as const;
const STATUSES = ["considering", "preparing", "submitted", "abandoned"] as const;
/**
 * 冲/稳/保的分档系数（以「我的位次」为基准）：
 * - 目标位次 ≤ 基准 × 0.85 → 目标明显比你靠前，需要超常发挥 → 冲
 * - 目标位次 ≤ 基准 × 1.5  → 与你接近，正常发挥有机会 → 稳
 * - 更靠后 → 保底
 */
const REACH_RATIO = 0.85;
const SAFE_RATIO = 1.5;

/** 生成步骤（顺序即展示顺序，与后端真实阶段一致） */
const stepItems = computed(() => [
  { key: "stepSubmit", label: t("views.portal.plan.stepSubmit") },
  { key: "stepGen", label: t("views.portal.plan.stepGen") },
  { key: "stepSave", label: t("views.portal.plan.stepSave") }
]);
/** 层次徽章：institutions.level → 文案键 */
const LEVEL_KEYS: Record<string, string> = {
  "985": "views.portal.schools.level.l985",
  "211": "views.portal.schools.level.l211",
  double_first_class: "views.portal.schools.level.doubleFirst",
  undergraduate: "views.portal.schools.level.nonDouble",
  vocational: "views.portal.plan.lvVocational",
  overseas: "views.portal.schools.level.overseas"
};

const loading = ref(false);
const saving = ref(false);
const savingId = ref("");
const generating = ref(false);
const stepDone = ref(0);
const elapsed = ref(0);

const targets = ref<StudyTarget[]>([]);
const plan = ref<StudyPlan | null>(null);
const checkins = ref<PlanCheckin[]>([]);
const checkinDays = ref<string[]>([]);
const baseline = ref<PlanBaseline | null>(null);
/** 院校字典：冲稳保分层与徽章、校徽的数据源 */
const instMap = ref<Map<string, InstitutionSummary>>(new Map());
/** 当前选中的目标（生成方案的作用对象） */
const selectedId = ref("");

const kindLabel = (k: string) =>
  ({
    kaoyan: t("views.portal.plan.kindKaoyan"),
    baoyan: t("views.portal.plan.kindBaoyan"),
    liuxue: t("views.portal.plan.kindLiuxue"),
    job: t("views.portal.plan.kindJob")
  })[k] ?? k;

const statusLabel = (s: string) =>
  ({
    considering: t("views.portal.plan.stConsidering"),
    preparing: t("views.portal.plan.stPreparing"),
    submitted: t("views.portal.plan.stSubmitted"),
    abandoned: t("views.portal.plan.stAbandoned")
  })[s] ?? s;

const instOf = (tg: StudyTarget): InstitutionSummary | null =>
  (tg.institution_id ? instMap.value.get(tg.institution_id) : undefined) ?? null;

const levelBadge = (tg: StudyTarget): string => {
  const inst = instOf(tg);
  if (!inst) return "";
  const key = LEVEL_KEYS[inst.level];
  return key ? t(key) : inst.level;
};

const fmtRank = (n: number | null | undefined): string => (n == null ? "—" : n.toLocaleString("zh-CN"));

// ---------------- 基准 ----------------

const baseRank = computed<number | null>(() => baseline.value?.rank ?? null);
const reachCut = computed<number | null>(() => (baseRank.value ? Math.round(baseRank.value * REACH_RATIO) : null));
const safeCut = computed<number | null>(() => (baseRank.value ? Math.round(baseRank.value * SAFE_RATIO) : null));

const baselineText = computed(() => {
  const b = baseline.value;
  if (!b?.rank) return t("views.portal.plan.baselineNoneTip");
  const parts: string[] = [];
  if (b.score) {
    const date =
      b.score_source === "mock" && b.score_date
        ? `（${b.score_date.slice(5).replace("-", "/")} ${t("views.portal.plan.baselineMock")}）`
        : "";
    parts.push(t("views.portal.plan.baselineScore", { n: b.score }) + date);
  }
  const rankText = b.rank_source === "estimated" ? `≈ ${fmtRank(b.rank)}` : fmtRank(b.rank);
  parts.push(t("views.portal.plan.baselineRank", { n: rankText }));
  return parts.join(" · ");
});

const cutText = computed(() => {
  if (!baseRank.value) return "";
  return t("views.portal.plan.baselineCuts", { a: fmtRank(reachCut.value), b: fmtRank(safeCut.value) });
});

const baselineHint = computed(() => {
  const b = baseline.value;
  if (b?.score_source === "mock" && b.score_date) {
    return t("views.portal.plan.baselineHintMock", { d: b.score_date, n: b.score ?? 0 });
  }
  return t("views.portal.plan.baselineHint");
});

/** 无基准时的兜底：院校库位次三分位（明确标注为「粗分」） */
const rankCut = computed(() => {
  const ranks = [...instMap.value.values()].map((s) => s.min_rank).filter((r): r is number => r != null);
  if (ranks.length === 0) return { p33: Number.POSITIVE_INFINITY, p67: Number.POSITIVE_INFINITY };
  const sorted = [...ranks].sort((a, b) => a - b);
  const at = (q: number): number => sorted[Math.min(sorted.length - 1, Math.floor(sorted.length * q))] ?? 0;
  return { p33: at(0.33), p67: at(0.67) };
});

type Tier = "reach" | "stable" | "safe";

/**
 * 分档：目标院校位次 vs 我的位次。
 *
 * 无法比较的目标返回 `null`（求职目标没有院校、海外院校没有位次数据），
 * 这些目标进「待评估」，不再被默认塞进「稳」。
 */
const tierOf = (tg: StudyTarget): Tier | null => {
  const inst = instOf(tg);
  const rank = inst?.min_rank ?? null;
  if (!inst || rank == null) return null;
  const base = baseRank.value;
  if (base == null) {
    if (rank <= rankCut.value.p33) return "reach";
    if (rank <= rankCut.value.p67) return "stable";
    return "safe";
  }
  if (rank <= base * REACH_RATIO) return "reach";
  if (rank <= base * SAFE_RATIO) return "stable";
  return "safe";
};

const tierSub = (tier: Tier): string => {
  if (baseRank.value && reachCut.value && safeCut.value) {
    if (tier === "reach") return t("views.portal.plan.subReachRanked", { n: fmtRank(reachCut.value) });
    if (tier === "stable") return t("views.portal.plan.subStableRanked", { a: fmtRank(reachCut.value + 1), b: fmtRank(safeCut.value) });
    return t("views.portal.plan.subSafeRanked", { n: fmtRank(safeCut.value) });
  }
  if (tier === "reach") return t("views.portal.plan.tierSubReach");
  if (tier === "stable") return t("views.portal.plan.tierSubStable");
  return t("views.portal.plan.tierSubSafe");
};

const tierColumns = computed(() => {
  const by = (tier: Tier) => targets.value.filter((tg) => tierOf(tg) === tier);
  return [
    { key: "reach" as Tier, label: t("views.portal.plan.reach"), sub: tierSub("reach"), items: by("reach") },
    { key: "stable" as Tier, label: t("views.portal.plan.stable"), sub: tierSub("stable"), items: by("stable") },
    { key: "safe" as Tier, label: t("views.portal.plan.safe"), sub: tierSub("safe"), items: by("safe") }
  ];
});

const pendingTargets = computed(() => targets.value.filter((tg) => tierOf(tg) === null));

/** 待评估原因：求职目标 / 海外申请制 / 未绑定院校 / 暂无位次数据 */
const pendingReason = (tg: StudyTarget): string => {
  if (tg.kind === "job") return t("views.portal.plan.pendingReasonJob");
  const inst = instOf(tg);
  if (!inst) return t("views.portal.plan.pendingReasonNoSchool");
  if (inst.level === "overseas") return t("views.portal.plan.pendingReasonOverseas");
  return t("views.portal.plan.pendingReasonNoRank");
};

/** 目标位次与我的位次之差（正数=目标更靠前，即更难） */
const rankDelta = (tg: StudyTarget): string => {
  const rank = instOf(tg)?.min_rank;
  const base = baseRank.value;
  if (rank == null || base == null) return "";
  const d = base - rank;
  if (Math.abs(d) < Math.max(50, Math.round(base * 0.02))) return t("views.portal.plan.rankNear");
  return d > 0
    ? t("views.portal.plan.rankHigher", { n: fmtRank(d) })
    : t("views.portal.plan.rankLower", { n: fmtRank(-d) });
};

const selectedTarget = computed(() => targets.value.find((tg) => tg.id === selectedId.value) ?? null);

/** 方案面板顶部的目标描述 */
const planTargetText = computed(() => {
  const tg = selectedTarget.value;
  if (!tg) return t("views.portal.plan.planForNone");
  const parts = [tg.institution_name, tg.major_name, kindLabel(tg.kind)].filter(Boolean);
  return parts.join(" · ");
});

/** 当前方案绑定的目标（用于卡片回显「已生成」/「当前方案」） */
const planOf = (tg: StudyTarget): StudyPlan | null =>
  plan.value && plan.value.target_id === tg.id ? plan.value : null;
const isCurrent = (tg: StudyTarget): boolean => plan.value?.target_id === tg.id;

/** 方案自身绑定的目标描述（不随卡片选中而变，避免「点 A 卡却显示 B 的方案」） */
const boundTargetText = computed(() => {
  const tid = plan.value?.target_id;
  if (!tid) return "";
  const tg = targets.value.find((x) => x.id === tid);
  return tg ? [tg.institution_name, tg.major_name].filter(Boolean).join(" · ") : "";
});

/** 方案面板标题右侧：清楚说明这份方案属于谁、什么时候需要重新生成 */
const headerTip = computed(() => {
  if (!plan.value) return planTargetText.value;
  if (!boundTargetText.value) return t("views.portal.plan.planForNone");
  const base = t("views.portal.plan.planBoundTo", { s: boundTargetText.value });
  const switched = selectedId.value && selectedId.value !== plan.value.target_id;
  return switched ? `${base} · ${t("views.portal.plan.planSwitchHint")}` : base;
});

/** 备考跟踪解锁条件：已有带阶段内容的方案（AI 产出） */
const trackingReady = computed(() => !!plan.value && plan.value.phases.length > 0);
/** 趋势解锁条件：至少 2 个不同日期的模考分 */
const scoredByDay = computed<{ date: string; score: number }[]>(() => {
  const map = new Map<string, number[]>();
  checkins.value
    .filter((c) => c.mock_score !== null)
    .forEach((c) => {
      const arr = map.get(c.log_date) ?? [];
      arr.push(c.mock_score as number);
      map.set(c.log_date, arr);
    });
  return [...map.entries()]
    .map(([date, arr]) => ({ date, score: arr.reduce((a, b) => a + b, 0) / arr.length }))
    .sort((a, b) => a.date.localeCompare(b.date));
});
const trendReady = computed(() => scoredByDay.value.length >= 2);

const WEEK_LABELS = ["一", "二", "三", "四", "五", "六", "日"];
const fmtDate = (d: Date) =>
  `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, "0")}-${String(d.getDate()).padStart(2, "0")}`;
const today = (): string => fmtDate(new Date());

/** 最近 3 整周（对齐周一，含今天），列头与星期对齐 */
const calendar = computed(() => {
  const set = new Set(checkinDays.value);
  const now = new Date();
  const today = new Date(now.getFullYear(), now.getMonth(), now.getDate());
  // 本周一（周一为一周之始）
  const dow = (today.getDay() + 6) % 7;
  const monday = new Date(today.getTime() - dow * 86400000);
  const out: { date: string; day: number; done: boolean; today: boolean; future: boolean }[] = [];
  for (let i = 0; i < 21; i += 1) {
    const d = new Date(monday.getTime() + i * 86400000);
    const key = fmtDate(d);
    out.push({ date: key, day: d.getDate(), done: set.has(key), today: key === fmtDate(today), future: d > today });
  }
  return out;
});

/** 连续打卡天数（从今天或昨天往前数） */
const streak = computed(() => {
  const set = new Set(checkinDays.value);
  const now = new Date();
  const today = new Date(now.getFullYear(), now.getMonth(), now.getDate());
  let cursor = new Date(today.getTime());
  if (!set.has(fmtDate(cursor))) {
    cursor = new Date(cursor.getTime() - 86400000);
    if (!set.has(fmtDate(cursor))) return 0;
  }
  let n = 0;
  while (set.has(fmtDate(cursor))) {
    n += 1;
    cursor = new Date(cursor.getTime() - 86400000);
  }
  return n;
});

/** 本周一到今天的打卡天数 */
const weekCount = computed(() => {
  const set = new Set(checkinDays.value);
  const now = new Date();
  const today = new Date(now.getFullYear(), now.getMonth(), now.getDate());
  const dow = (today.getDay() + 6) % 7;
  let n = 0;
  for (let i = 0; i <= dow; i += 1) {
    if (set.has(fmtDate(new Date(today.getTime() - i * 86400000)))) n += 1;
  }
  return n;
});

/** 累计学习小时（最近 30 天记录） */
const totalHours = computed(() => {
  const total = checkins.value.reduce((a, c) => a + (c.minutes || 0), 0);
  return (total / 60).toFixed(1).replace(/\.0$/, "");
});

const checkedToday = computed(() => checkinDays.value.includes(today()));

/** 今日摘要：今天已记录几项、共多长时间 */
const todaySummary = computed(() => {
  const rows = checkins.value.filter((c) => c.log_date === today());
  if (!rows.length) return "";
  const mins = rows.reduce((a, c) => a + (c.minutes || 0), 0);
  return t("views.portal.plan.todaySummary", { n: rows.length, m: fmtMinutes(mins) });
});

/** 记录列表按天分组：同一天多条合并成一行（任务名合并、时长求和、分数取最新） */
const checkinGroups = computed(() => {
  const map = new Map<string, { date: string; tasks: string[]; minutes: number; score: number | null }>();
  [...checkins.value]
    .sort((a, b) => b.log_date.localeCompare(a.log_date))
    .forEach((c) => {
      const g = map.get(c.log_date) ?? { date: c.log_date, tasks: [], minutes: 0, score: null };
      g.tasks.push(c.task_key);
      g.minutes += c.minutes || 0;
      if (c.mock_score !== null) g.score = c.mock_score;
      map.set(c.log_date, g);
    });
  return [...map.values()];
});

const fmtMinutes = (m: number): string => (m >= 60 ? `${(m / 60).toFixed(m % 60 === 0 ? 0 : 1)}${t("views.portal.plan.hourUnit")}` : `${m}${t("views.portal.plan.minUnit")}`);
const fmtScore = (n: number): string => Number.isInteger(n) ? String(n) : n.toFixed(1);

const cellTitle = (d: { date: string; done: boolean; today: boolean; future: boolean }): string => {
  if (d.future) return t("views.portal.plan.calFuture");
  if (d.today) return t("views.portal.plan.calTodayDone", { s: d.done ? t("views.portal.plan.calYes") : t("views.portal.plan.calNo") });
  return t(d.done ? "views.portal.plan.calDoneTitle" : "views.portal.plan.calBackfill");
};

const cellClick = (d: { date: string; future: boolean }): void => {
  if (d.future) return;
  openCheckin(d.date, false);
};

const scoreOption = computed<echarts.EChartsOption>(() => ({
  tooltip: {
    trigger: "axis",
    valueFormatter: (v) => `${v}${t("views.portal.plan.scoreSuffix")}`
  },
  grid: { left: 36, right: 14, top: 16, bottom: 26 },
  xAxis: {
    type: "category",
    boundaryGap: false,
    data: scoredByDay.value.map((d) => d.date.slice(5))
  },
  yAxis: { type: "value", scale: true },
  series: [
    {
      type: "line",
      smooth: true,
      symbolSize: 6,
      areaStyle: { opacity: 0.15 },
      data: scoredByDay.value.map((d) => Math.round(d.score * 10) / 10)
    }
  ]
}));

/** 打卡可选任务：当前方案的阶段与任务（也可自由输入） */
const taskOptions = computed(() => {
  const out: string[] = [];
  plan.value?.phases.forEach((ph) => {
    if (ph.title) out.push(ph.title);
    ph.tasks?.forEach((tk) => tk && out.push(tk));
  });
  return [...new Set(out)].slice(0, 40);
});

// ---------------- 打字机 ----------------

/**
 * 打字机：把结构化方案摊平成「字符序列」。
 *
 * 思路：整份方案（标题 → 各阶段标题/周期/重点/任务 → 建议）按顺序拼成一条带偏移的
 * 文本流，rAF 只推进一个 `typed` 字符数，渲染时用「段内偏移」切片还原原来的结构。
 * 这样既能逐字吐，又保留时间线、列表的排版，不必把 DOM 拆成字符节点。
 */
interface RevealSeg {
  key: string;
  text: string;
  start: number;
}

/** 段间静默字符数：让换标题、换条目时有一拍停顿，读起来像在写而不是在刷 */
const SEG_GAP = 5;

const segs = ref<RevealSeg[]>([]);
const typed = ref(0);
const typing = ref(false);
const totalChars = computed(() => {
  const last = segs.value[segs.value.length - 1];
  return last ? last.start + last.text.length : 0;
});
const segByKey = computed(() => new Map(segs.value.map((s) => [s.key, s])));

const buildSegs = (p: StudyPlan): RevealSeg[] => {
  const raw: { key: string; text: string }[] = [];
  if (p.title) raw.push({ key: "title", text: p.title });
  p.phases.forEach((ph, i) => {
    if (ph.title) raw.push({ key: `pt${i}`, text: ph.title });
    if (ph.weeks) raw.push({ key: `pw${i}`, text: ph.weeks });
    if (ph.focus) raw.push({ key: `pf${i}`, text: ph.focus });
    ph.tasks?.forEach((tk, j) => {
      if (tk) raw.push({ key: `tk${i}-${j}`, text: tk });
    });
  });
  if (p.advice?.length) {
    p.advice.forEach((a, i) => {
      if (a) raw.push({ key: `adv${i}`, text: a });
    });
  }
  let cursor = 0;
  return raw.map((item) => {
    const seg = { ...item, start: cursor };
    cursor += item.text.length + SEG_GAP;
    return seg;
  });
};

const shown = (key: string): string => {
  const seg = segByKey.value.get(key);
  if (!seg) return "";
  const n = typed.value - seg.start;
  if (n <= 0) return "";
  return n >= seg.text.length ? seg.text : seg.text.slice(0, n);
};

const visible = (key: string): boolean => {
  const seg = segByKey.value.get(key);
  return !!seg && typed.value > seg.start;
};

const cursorKey = computed(() => {
  if (!typing.value) return "";
  const seg = segs.value.find((s) => typed.value >= s.start && typed.value < s.start + s.text.length);
  return seg?.key ?? "";
});

let rafId = 0;
let lastFrameAt = 0;
let budget = 0;
let currentCps = 180;

const stopTicker = (): void => {
  if (rafId) {
    cancelAnimationFrame(rafId);
    rafId = 0;
  }
  lastFrameAt = 0;
  budget = 0;
};

const tick = (now: number): void => {
  rafId = 0;
  const dt = lastFrameAt ? Math.min(now - lastFrameAt, 100) : 16;
  lastFrameAt = now;
  budget += dt;
  const perChar = 1000 / currentCps;
  const chars = Math.floor(budget / perChar);
  if (chars > 0) {
    budget -= chars * perChar;
    // 单帧最多 8 字：既追得上，也不会一帧刷出一大段
    typed.value = Math.min(totalChars.value, typed.value + Math.min(chars, 8));
  }
  if (typed.value >= totalChars.value) {
    typing.value = false;
    stopTicker();
    return;
  }
  rafId = requestAnimationFrame(tick);
};

/** 开始吐字：总时长目标 ~4.5s，长方案自动提速，短方案也不会慢吞吞 */
const startTyping = (): void => {
  stopTicker();
  typed.value = 0;
  typing.value = true;
  currentCps = Math.min(420, Math.max(120, Math.round(totalChars.value / 4.5)));
  rafId = requestAnimationFrame(tick);
};

const skipTyping = (): void => {
  stopTicker();
  typed.value = totalChars.value;
  typing.value = false;
};

/** 直接展示（载入既有方案时不做动画） */
const showAll = (p: StudyPlan): void => {
  stopTicker();
  segs.value = buildSegs(p);
  typed.value = totalChars.value;
  typing.value = false;
};

// ---------------- 目标 ----------------

const dialogVisible = ref(false);
const editing = ref<StudyTarget | null>(null);
const schoolLoading = ref(false);
const schoolOptions = ref<InstitutionSummary[]>([]);
const majorOptions = ref<MajorSummary[]>([]);
const form = reactive<{ kind: string; institution_id: string; major_id: string; note: string }>({
  kind: "kaoyan",
  institution_id: "",
  major_id: "",
  note: ""
});

const searchSchool = async (keyword: string) => {
  schoolLoading.value = true;
  try {
    const res = await institutionApi.list({ keyword: keyword || undefined, page: 1, page_size: 20 });
    schoolOptions.value = res.items;
  } catch {
    schoolOptions.value = [];
  } finally {
    schoolLoading.value = false;
  }
};

const onSchoolChange = async (id: string) => {
  form.major_id = "";
  majorOptions.value = [];
  if (!id) return;
  try {
    const detail: InstitutionDetail = await institutionApi.detail(id);
    majorOptions.value = detail.majors;
  } catch {
    majorOptions.value = [];
  }
};

/** 已选院校（优先取全量院校表，编辑态只有一条占位时也能拿到位次信息） */
const schoolMeta = computed<InstitutionSummary | null>(() => {
  const id = form.institution_id;
  if (!id) return null;
  return instMap.value.get(id) ?? schoolOptions.value.find((s) => s.id === id) ?? null;
});

/** 选校后立刻告诉用户「这所学校会落到哪一档」，避免加完才发现进待评估 */
const schoolHintWarn = computed(() => {
  const m = schoolMeta.value;
  return !!m && (m.level === "overseas" || m.min_rank == null);
});

const schoolHint = computed(() => {
  const m = schoolMeta.value;
  if (!m) return "";
  if (m.level === "overseas") return t("views.portal.plan.schoolHintOverseas");
  if (m.min_rank == null) return t("views.portal.plan.schoolHintNoRank");
  return t("views.portal.plan.schoolHintRanked", { n: fmtRank(m.min_rank) });
});

/** 求职目标不需要院校/专业，切换时清空，避免出现「南洋理工 + 求职」这种组合 */
const onKindChange = (k: string): void => {
  if (k === "job") {
    form.institution_id = "";
    form.major_id = "";
    majorOptions.value = [];
  }
};

const openTarget = (tg?: StudyTarget) => {
  editing.value = tg ?? null;
  form.kind = tg?.kind ?? "kaoyan";
  form.institution_id = tg?.institution_id ?? "";
  form.major_id = tg?.major_id ?? "";
  form.note = tg?.note ?? "";
  majorOptions.value = [];
  schoolOptions.value = tg?.institution_id
    ? [{ id: tg.institution_id, name: tg.institution_name ?? "" } as InstitutionSummary]
    : [];
  if (tg?.institution_id) onSchoolChange(tg.institution_id);
  if (!tg) searchSchool("");
  dialogVisible.value = true;
};

const submitTarget = async () => {
  if (!form.kind) return;
  if (!editing.value && form.kind !== "job" && !form.institution_id) {
    ElMessage.warning(t("views.portal.plan.schoolRequired"));
    return;
  }
  saving.value = true;
  try {
    if (editing.value) {
      const updated = await updatePlanTargetApi(editing.value.id, { note: form.note });
      const idx = targets.value.findIndex((x) => x.id === updated.id);
      if (idx >= 0) targets.value[idx] = updated;
      ElMessage.success(t("views.portal.plan.saved"));
    } else {
      const created = await createPlanTargetApi({
        kind: form.kind,
        institution_id: form.institution_id || undefined,
        major_id: form.major_id || undefined,
        note: form.note || undefined
      });
      ElMessage.success(t("views.portal.plan.added"));
      await loadTargets();
      if (!selectedId.value) selectTarget(created);
    }
    dialogVisible.value = false;
  } catch {
    /* request 拦截器已提示 */
  } finally {
    saving.value = false;
  }
};

const changeStatus = async (tg: StudyTarget, status: string) => {
  savingId.value = tg.id;
  try {
    const updated = await updatePlanTargetApi(tg.id, { status });
    const idx = targets.value.findIndex((x) => x.id === updated.id);
    if (idx >= 0) targets.value[idx] = updated;
    ElMessage.success(t("views.portal.plan.statusUpdated"));
  } catch {
    /* ignore */
  } finally {
    savingId.value = "";
  }
};

const removeTarget = async (tg: StudyTarget) => {
  try {
    await ElMessageBox.confirm(t("views.portal.plan.confirmDelete"), t("common.msg.confirmTitle"), {
      type: "warning",
      confirmButtonText: t("common.btn.ok"),
      cancelButtonText: t("common.btn.cancel")
    });
  } catch {
    return;
  }
  try {
    await deletePlanTargetApi(tg.id);
    targets.value = targets.value.filter((x) => x.id !== tg.id);
    if (selectedId.value === tg.id) selectedId.value = targets.value[0]?.id ?? "";
    if (editing.value?.id === tg.id) dialogVisible.value = false;
    ElMessage.success(t("views.portal.plan.deleted"));
  } catch {
    /* ignore */
  }
};

const selectTarget = (tg: StudyTarget): void => {
  selectedId.value = tg.id;
};

// ---------------- 基准弹窗 ----------------

const baselineDialog = ref(false);
const blForm = reactive<{ score: number | undefined; rank: number | undefined }>({
  score: undefined,
  rank: undefined
});

const openBaseline = () => {
  const b = baseline.value;
  blForm.score = b?.score ?? undefined;
  blForm.rank = b?.rank_source === "manual" ? (b.rank ?? undefined) : undefined;
  baselineDialog.value = true;
};

const submitBaseline = async () => {
  saving.value = true;
  try {
    baseline.value = await updatePlanBaselineApi({
      score: blForm.score ?? undefined,
      rank: blForm.rank ?? undefined
    });
    ElMessage.success(t("views.portal.plan.baselineSaved"));
    baselineDialog.value = false;
  } catch {
    /* request 拦截器已提示 */
  } finally {
    saving.value = false;
  }
};

const clearBaseline = async () => {
  saving.value = true;
  try {
    baseline.value = await updatePlanBaselineApi({});
    ElMessage.success(t("views.portal.plan.baselineCleared"));
    baselineDialog.value = false;
  } catch {
    /* ignore */
  } finally {
    saving.value = false;
  }
};

// ---------------- AI 规划（分步 + 可停止 + 打字机） ----------------

let aborter: AbortController | null = null;
let stepTimer = 0;

const generateFor = async (tg: StudyTarget): Promise<void> => {
  if (generating.value) return;
  if (plan.value) {
    try {
      await ElMessageBox.confirm(
        t("views.portal.plan.confirmRegen"),
        t("views.portal.plan.regen"),
        { type: "warning", confirmButtonText: t("common.btn.ok"), cancelButtonText: t("common.btn.cancel") }
      );
    } catch {
      return;
    }
  }
  selectedId.value = tg.id;
  generating.value = true;
  stepDone.value = 1;
  elapsed.value = 0;
  typing.value = false;
  segs.value = [];
  typed.value = 0;
  aborter = new AbortController();
  const signal = aborter.signal;
  const t0 = Date.now();
  // 步骤 0「提交目标」即时完成，步骤 1「生成方案」持续到 AI 返回，
  // 返回时后端已同事务写入规划库，故步骤 2 同时落定。
  stepTimer = window.setInterval(() => {
    elapsed.value = Math.round((Date.now() - t0) / 1000);
  }, 500);
  try {
    const res = await generatePlanApi(tg.id, signal);
    stepDone.value = stepItems.value.length;
    plan.value = res;
    segs.value = buildSegs(res);
    startTyping();
    ElMessage.success(t("views.portal.plan.planReady"));
  } catch {
    stepDone.value = 0;
  } finally {
    window.clearInterval(stepTimer);
    generating.value = false;
    aborter = null;
  }
};

const abortGenerate = (): void => {
  aborter?.abort();
  ElMessage.info(t("views.portal.plan.genAborted"));
};

const stopAll = (): void => {
  aborter?.abort();
  if (stepTimer) window.clearInterval(stepTimer);
  stopTicker();
};

onBeforeUnmount(() => {
  stopAll();
  teardownAlign();
  teardownTierMeasure();
});

// ---------------- 打卡 ----------------

const checkinVisible = ref(false);
/** 打卡日期（今天或补打卡选中的过去日期） */
const ckDate = ref(today());
const ck = reactive<{ task_key: string; minutes: number; isMock: boolean; mock_score: number | undefined; note: string }>({
  task_key: "",
  minutes: 60,
  isMock: false,
  mock_score: undefined,
  note: ""
});

const ckDateLabel = computed(() => {
  const [, m, d] = ckDate.value.split("-");
  return `${Number(m)}月${Number(d)}日`;
});
/** 该日期已有记录（弹窗内提示保存会更新） */
const editingDateExists = computed(() => checkinDays.value.includes(ckDate.value));
/** 快捷任务：优先取方案里的具体任务（跳过阶段标题） */
const taskQuickPicks = computed(() => {
  const out: string[] = [];
  plan.value?.phases.forEach((ph) => ph.tasks?.forEach((tk) => tk && out.push(tk)));
  return [...new Set(out)].slice(0, 4);
});

const openCheckin = (date: string, isToday: boolean) => {
  ckDate.value = date;
  // 该日期已有记录时预填第一条，方便直接改
  const rows = checkins.value.filter((c) => c.log_date === date);
  const first = rows[0];
  if (first) {
    ck.task_key = first.task_key;
    ck.minutes = first.minutes;
    ck.isMock = first.mock_score !== null;
    ck.mock_score = first.mock_score ?? undefined;
    ck.note = first.note ?? "";
  } else {
    ck.task_key = isToday && taskQuickPicks.value[0] ? taskQuickPicks.value[0] : "";
    ck.minutes = 60;
    ck.isMock = false;
    ck.mock_score = undefined;
    ck.note = "";
  }
  checkinVisible.value = true;
};

const submitCheckin = async () => {
  if (!ck.task_key.trim()) {
    ElMessage.warning(t("views.portal.plan.taskRequired"));
    return;
  }
  saving.value = true;
  try {
    await upsertCheckinApi({
      log_date: ckDate.value,
      task_key: ck.task_key.trim(),
      minutes: ck.minutes,
      mock_score: ck.isMock && ck.mock_score !== undefined ? ck.mock_score : undefined,
      note: ck.note || undefined
    });
    ElMessage.success(t("views.portal.plan.checkinSaved"));
    checkinVisible.value = false;
    await Promise.all([loadPlan(), loadBaseline()]);
  } catch {
    /* ignore */
  } finally {
    saving.value = false;
  }
};

// ---------------- 载入 ----------------

const loadTargets = async () => {
  try {
    const res = await getPlanTargetsApi();
    targets.value = res.items;
  } catch {
    targets.value = [];
  }
};

/** 全量院校（轻量摘要）：用于冲稳保分层、层次徽章与校徽展示 */
const loadInstitutions = async () => {
  try {
    const res = await institutionApi.list({ page: 1, page_size: 300 });
    instMap.value = new Map(res.items.map((s) => [s.id, s]));
  } catch {
    instMap.value = new Map();
  }
};

const loadPlan = async () => {
  try {
    const res = await getCurrentPlanApi(30);
    plan.value = res.plan ?? null;
    checkins.value = res.checkins ?? [];
    checkinDays.value = res.checkin_days ?? [];
    if (plan.value) showAll(plan.value);
  } catch {
    plan.value = null;
  }
};

const loadBaseline = async () => {
  try {
    baseline.value = await getPlanBaselineApi();
  } catch {
    baseline.value = null;
  }
};

// ---------------- 分层列高：恒定一张目标卡的高度，第二行起列内滚动 ----------------

const tierCardRef = ref<HTMLElement | null>(null);
/** 单列内容区高度 = 一张目标卡的实际高度（未测得时用 CSS 兜底值） */
const tierListH = ref<number | null>(null);
let tierRo: ResizeObserver | null = null;

const tierListStyle = computed(() => (tierListH.value ? { height: `${tierListH.value}px` } : {}));

/** 取同列最高的那张卡（带备注的卡更高），加上顶部徽章露出空间，保证不裁切 */
const LIST_PAD_TOP = 10;
const measureTierCards = (): void => {
  const cards = tierCardRef.value?.querySelectorAll<HTMLElement>(".target-card");
  if (!cards || cards.length === 0) return;
  let h = 0;
  cards.forEach((c) => {
    h = Math.max(h, c.offsetHeight);
  });
  const total = h > 0 ? h + LIST_PAD_TOP : 0;
  if (total > 0 && Math.abs(total - (tierListH.value ?? 0)) > 1) tierListH.value = total;
};

/** 卡片换行（列宽变化）会让卡变高，需要重测 */
const setupTierMeasure = (): void => {
  if (!tierCardRef.value) return;
  tierRo = new ResizeObserver(() => measureTierCards());
  tierRo.observe(tierCardRef.value);
  void nextTick(measureTierCards);
};

const teardownTierMeasure = (): void => {
  tierRo?.disconnect();
  tierRo = null;
};

watch(targets, () => {
  void nextTick(measureTierCards);
});

// ---------------- 布局对齐：方案卡底部与侧栏（模拟成绩趋势）对齐 ----------------

const sideRef = ref<HTMLElement | null>(null);
const sideH = ref(0);
const isWide = ref(true);
let sideRo: ResizeObserver | null = null;
let mq: MediaQueryList | null = null;

/** 宽屏下方案卡高度锁定为侧栏高度（内容超高内部滚动，矮则撑满空间） */
const planMainStyle = computed(() =>
  isWide.value && sideH.value ? { height: `${sideH.value}px` } : {}
);

const setupAlign = (): void => {
  mq = window.matchMedia("(min-width: 1101px)");
  isWide.value = mq.matches;
  mq.addEventListener("change", onMqChange);
  sideRo = new ResizeObserver((entries) => {
    for (const en of entries) sideH.value = en.contentRect.height;
  });
  if (sideRef.value) sideRo.observe(sideRef.value);
};

const onMqChange = (e: MediaQueryList | MediaQueryListEvent): void => {
  isWide.value = e.matches;
};

const teardownAlign = (): void => {
  mq?.removeEventListener("change", onMqChange);
  mq = null;
  sideRo?.disconnect();
  sideRo = null;
};

onMounted(async () => {
  setupAlign();
  setupTierMeasure();
  loading.value = true;
  await Promise.all([loadTargets(), loadPlan(), loadInstitutions(), loadBaseline()]);
  // 默认选中当前方案绑定的目标，其次第一个目标
  selectedId.value = plan.value?.target_id ?? targets.value[0]?.id ?? "";
  loading.value = false;
  void nextTick(measureTierCards);
});
</script>

<style lang="scss" scoped>
.primary-btn, .ghost-btn {
  display: inline-flex; align-items: center; gap: 6px; height: 32px; padding: 0 14px;
  border-radius: 10px; font-size: 13px; cursor: pointer; transition: all 0.18s ease; border: 1px solid transparent;
}
.primary-btn {
  background: var(--el-color-primary); color: var(--el-color-white); box-shadow: 0 2px 8px color-mix(in srgb, var(--el-color-primary) 28%, transparent);
  &:hover { filter: brightness(1.06); transform: translateY(-1px); }
  &:disabled { opacity: 0.55; cursor: not-allowed; transform: none; }
}
.ghost-btn {
  background: var(--el-fill-color-light); color: var(--el-text-color-regular); border-color: var(--el-border-color-lighter);
  &:hover { background: var(--el-fill-color); color: var(--el-color-primary); }
  &.wide { width: 100%; justify-content: center; margin-top: 12px; }
  &.highlighted {
    background: var(--el-color-primary); color: var(--el-color-white); border-color: transparent;
    box-shadow: 0 2px 10px color-mix(in srgb, var(--el-color-primary) 30%, transparent);
    &:hover { filter: brightness(1.06); color: var(--el-color-white); }
  }
}

// ---------------- 基准条 ----------------
.baseline-bar {
  display: flex; align-items: center; gap: 10px; flex-wrap: wrap; margin-bottom: 12px;
  padding: 10px 14px; border-radius: 14px;
  background: color-mix(in srgb, var(--el-color-primary) 6%, transparent);
  border: 1px solid color-mix(in srgb, var(--el-color-primary) 18%, transparent);
  .bb-icon { color: var(--el-color-primary); font-size: 15px; flex: none; }
  .bb-title { font-size: 12.5px; font-weight: 600; color: var(--el-color-primary); flex: none; }
  .bb-main { font-size: 12.5px; color: var(--el-text-color-regular); }
  .bb-cuts { font-size: 11.5px; color: var(--el-text-color-secondary); font-variant-numeric: tabular-nums; }
  .bb-action { margin-left: auto; flex: none; }
  &.muted {
    background: var(--el-fill-color-lighter); border-color: var(--el-border-color-lighter);
    .bb-icon, .bb-title { color: var(--el-text-color-regular); }
  }
}

// ---------------- 冲稳保分层（一张大卡，内部三列，列内滚动） ----------------
.tier-card {
  padding: 14px 16px; border-radius: 20px; margin-bottom: 12px;
  background: color-mix(in srgb, var(--el-bg-color) 76%, transparent);
  border: 1px solid color-mix(in srgb, var(--el-border-color) 45%, transparent);
  box-shadow: 0 1px 2px rgba(16, 24, 40, 0.03), 0 18px 40px -28px rgba(16, 24, 40, 0.22);
  backdrop-filter: saturate(180%) blur(18px);
}
.tier-grid { display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); gap: 14px; align-items: start; }
.tier-col { display: flex; flex-direction: column; gap: 10px; min-width: 0; }
// 单列高度 = 一张目标卡（脚本按真实卡高写入内联 height，含顶部徽章露出空间），第 2 张起该列内滚动
.tier-list {
  display: flex; flex-direction: column; gap: 10px;
  height: 224px; padding: 10px 6px 0 0; overflow-y: auto;
  scrollbar-width: thin;
  scrollbar-color: color-mix(in srgb, var(--el-text-color-placeholder) 32%, transparent) transparent;
  &::-webkit-scrollbar { width: 6px; }
  &::-webkit-scrollbar-thumb { border-radius: 999px; background: color-mix(in srgb, var(--el-text-color-placeholder) 32%, transparent); }
  &::-webkit-scrollbar-track { background: transparent; }
  .target-card { flex: 0 0 auto; }
}
.tier-head {
  display: flex; align-items: baseline; gap: 8px; padding: 0 2px;
  .tier-name { font-size: 14px; font-weight: 700; }
  .tier-name.reach { color: var(--el-color-danger); }
  .tier-name.stable { color: var(--el-color-warning); }
  .tier-name.safe { color: var(--el-color-success); }
  .tier-count { font-size: 13px; color: var(--el-text-color-primary); font-variant-numeric: tabular-nums; }
  .tier-sub { flex: 1; font-size: 11.5px; color: var(--el-text-color-secondary); text-align: right; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
}
.target-card {
  position: relative; display: flex; flex-direction: column; padding: 14px 16px; border-radius: 16px; cursor: pointer;
  background: color-mix(in srgb, var(--el-bg-color) 76%, transparent);
  border: 1.5px solid color-mix(in srgb, var(--el-border-color) 45%, transparent);
  box-shadow: 0 1px 2px rgba(16, 24, 40, 0.03), 0 18px 40px -28px rgba(16, 24, 40, 0.22);
  backdrop-filter: saturate(180%) blur(18px);
  transition: border-color 0.18s ease, box-shadow 0.2s ease, transform 0.2s ease;
  &:hover { transform: translateY(-2px); box-shadow: 0 1px 2px rgba(16, 24, 40, 0.05), 0 22px 46px -26px rgba(16, 24, 40, 0.32); }
  &.selected { border-color: var(--el-color-primary); box-shadow: 0 0 0 3px color-mix(in srgb, var(--el-color-primary) 12%, transparent); }
  .tc-flag {
    position: absolute; top: -8px; right: 14px; padding: 1px 8px; border-radius: 999px;
    font-size: 10.5px; font-weight: 600; color: var(--el-color-white); background: var(--el-color-primary);
    box-shadow: 0 2px 8px color-mix(in srgb, var(--el-color-primary) 32%, transparent);
  }
  .tc-head { display: flex; align-items: center; gap: 8px; }
  .tc-logo { width: 26px; height: 26px; border-radius: 8px; object-fit: cover; flex: none; background: var(--el-fill-color); }
  .tc-logo-fallback { display: inline-flex; align-items: center; justify-content: center; font-size: 13px; font-weight: 600; color: var(--el-color-primary); }
  .tc-school { flex: 1; font-size: 14px; font-weight: 600; color: var(--el-text-color-primary); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .tc-badge { flex: none; padding: 1px 7px; border-radius: 6px; font-size: 10.5px; font-weight: 600; background: var(--el-fill-color-light); color: var(--el-text-color-secondary); }
  .tc-major { margin: 7px 0 3px; font-size: 12.5px; color: var(--el-text-color-regular); }
  .tc-rankline { margin: 0 0 4px; display: flex; align-items: center; gap: 8px; font-size: 11.5px; font-variant-numeric: tabular-nums;
    .tc-rank { color: var(--el-text-color-secondary); }
    .tc-delta { padding: 0 6px; border-radius: 5px; background: var(--el-fill-color-light); color: var(--el-text-color-regular); } }
  .tc-status { margin: 0; font-size: 11.5px; color: var(--el-text-color-secondary); display: flex; align-items: center; gap: 5px; flex-wrap: wrap;
    .dot { width: 6px; height: 6px; border-radius: 50%; background: var(--el-text-color-secondary); flex: none;
      &.preparing { background: var(--el-color-primary); }
      &.considering { background: var(--el-color-warning); }
      &.submitted { background: var(--el-color-success); }
      &.abandoned { background: var(--el-text-color-placeholder); } } }
  .tc-note { margin: 5px 0 0; font-size: 11.5px; line-height: 1.55; color: var(--el-text-color-secondary); display: -webkit-box; -webkit-line-clamp: 2; -webkit-box-orient: vertical; overflow: hidden; }
  .tc-why {
    margin: 6px 0 0; align-self: flex-start; padding: 1px 8px; border-radius: 999px;
    font-size: 10.5px; color: var(--el-color-warning);
    background: color-mix(in srgb, var(--el-color-warning) 12%, transparent);
  }
  .tc-foot { margin-top: 9px; padding-top: 8px; border-top: 1px solid var(--el-border-color-lighter); display: flex; align-items: center; gap: 12px; }
  .tc-locked { margin-left: auto; display: inline-flex; color: var(--el-color-success); font-size: 13px; }
}
.tc-link {
  border: none; background: transparent; padding: 0; font-size: 12.5px; color: var(--el-text-color-regular);
  cursor: pointer; transition: color 0.15s ease;
  &:hover { color: var(--el-color-primary); }
  &.primary { color: var(--el-color-primary); font-weight: 600; }
  &.danger { margin-left: auto; color: var(--el-text-color-placeholder); &:hover { color: var(--el-color-danger); } }
  &:disabled { color: var(--el-text-color-placeholder); cursor: not-allowed; }
}
.tier-empty {
  margin: auto 0; padding: 14px; text-align: center; font-size: 12px; color: var(--el-text-color-secondary);
  border: 1px dashed var(--el-border-color); border-radius: 12px; background: var(--el-fill-color-blank);
}

// ---------------- 待评估 ----------------
.pending-strip {
  margin-top: 12px; padding: 12px 14px; border-radius: 14px;
  border: 1px dashed var(--el-border-color); background: var(--el-fill-color-blank);
  .ps-head { display: flex; align-items: baseline; gap: 8px; flex-wrap: wrap; margin-bottom: 10px;
    .ps-title { font-size: 12.5px; font-weight: 600; color: var(--el-text-color-regular); }
    .ps-count { font-size: 12px; color: var(--el-text-color-regular); font-variant-numeric: tabular-nums; }
    .ps-tip { flex: 1; min-width: 0; font-size: 11.5px; color: var(--el-text-color-secondary); } }
  .ps-grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(240px, 1fr)); gap: 10px; }
}

// ---------------- 方案区 ----------------
.plan-layout { display: grid; grid-template-columns: minmax(0, 1fr) 340px; gap: 12px; align-items: start; }
.plan-main {
  display: flex; flex-direction: column;
  // 内容超出侧栏高度时在卡内滚动，保证底部始终与「模拟成绩趋势」对齐
  .plan-scroll {
    flex: 1; min-height: 0; overflow-y: auto; padding-right: 6px;
    scrollbar-width: thin;
    scrollbar-color: color-mix(in srgb, var(--el-text-color-placeholder) 32%, transparent) transparent;
    &::-webkit-scrollbar { width: 6px; }
    &::-webkit-scrollbar-thumb { border-radius: 999px; background: color-mix(in srgb, var(--el-text-color-placeholder) 32%, transparent); }
    &::-webkit-scrollbar-track { background: transparent; }
  }
}
.plan-section {
  padding: 16px 18px; border-radius: 20px;
  background: color-mix(in srgb, var(--el-bg-color) 76%, transparent);
  border: 1px solid color-mix(in srgb, var(--el-border-color) 45%, transparent);
  margin-bottom: 12px;
  box-shadow: 0 1px 2px rgba(16, 24, 40, 0.03), 0 18px 40px -28px rgba(16, 24, 40, 0.22);
  backdrop-filter: saturate(180%) blur(18px);
  header { display: flex; align-items: baseline; justify-content: space-between; gap: 8px; margin-bottom: 12px;
    h3 { margin: 0; font-size: 15px; font-weight: 600; color: var(--el-text-color-primary); }
    .plan-tip { font-size: 12px; color: var(--el-text-color-secondary); } }
}

.gen-steps {
  list-style: none; display: flex; gap: 6px; margin: 0 0 14px; padding: 0; flex-wrap: wrap;
  li { display: inline-flex; align-items: center; gap: 6px; padding: 5px 12px; border-radius: 999px; font-size: 12px;
    background: var(--el-fill-color-light); color: var(--el-text-color-secondary); transition: all 0.25s ease;
    .s-dot { width: 7px; height: 7px; border-radius: 50%; background: var(--el-border-color); flex: none; }
    &.done { background: color-mix(in srgb, var(--el-color-success) 12%, transparent); color: var(--el-color-success);
      .s-dot { background: var(--el-color-success); } }
    &.active { background: color-mix(in srgb, var(--el-color-primary) 12%, transparent); color: var(--el-color-primary); font-weight: 600;
      .s-dot { background: var(--el-color-primary); animation: pulse 1s ease infinite; } } }
}
@keyframes pulse { 50% { box-shadow: 0 0 0 4px color-mix(in srgb, var(--el-color-primary) 18%, transparent); } }

.gen-stream { border: 1px solid var(--el-border-color-lighter); border-radius: 12px; background: var(--el-fill-color-blank); padding: 14px 16px; }
.gen-status { display: flex; align-items: center; gap: 8px; margin: 0; font-size: 13px; color: var(--el-text-color-regular); }
.gen-actions { display: flex; align-items: center; justify-content: space-between; margin-top: 12px;
  .gen-elapsed { font-size: 12px; color: var(--el-text-color-secondary); font-variant-numeric: tabular-nums; } }
.spin {
  width: 14px; height: 14px; border-radius: 50%; border: 2px solid var(--el-border-color);
  border-top-color: var(--el-color-primary); animation: spin 0.8s linear infinite; flex: none;
}
@keyframes spin { to { transform: rotate(360deg); } }

.plan-empty {
  padding: 22px; text-align: center; border-radius: 12px; background: var(--el-fill-color-blank);
  border: 1px dashed var(--el-border-color);
  p { margin: 0 0 12px; font-size: 13px; line-height: 1.7; color: var(--el-text-color-secondary); }
  .primary-btn { margin: 0 auto; }
}
.plan-meta { display: flex; align-items: center; justify-content: space-between; margin-bottom: 6px; font-size: 12px; color: var(--el-text-color-secondary); }
.plan-title { margin: 0 0 14px; font-size: 17px; font-weight: 650; letter-spacing: -0.2px; color: var(--el-text-color-primary); min-height: 24px; }

.timeline { position: relative; padding-left: 22px; }
.tl-item {
  position: relative; padding-bottom: 18px;
  &::before { content: ""; position: absolute; left: -16px; top: 10px; bottom: -4px; width: 1.5px; background: var(--el-border-color-lighter); }
  &:last-child { padding-bottom: 0; &::before { display: none; } }
}
.tl-dot {
  position: absolute; left: -22px; top: 5px; width: 11px; height: 11px; border-radius: 50%;
  background: var(--el-bg-color); border: 2px solid var(--el-border-color);
  &.done { background: var(--el-color-primary); border-color: var(--el-color-primary); box-shadow: 0 0 0 3px color-mix(in srgb, var(--el-color-primary) 16%, transparent); }
}
.tl-head { display: flex; align-items: baseline; gap: 8px; }
.tl-phase { font-size: 14px; font-weight: 600; color: var(--el-text-color-primary); }
.tl-time { font-size: 12px; color: var(--el-text-color-secondary); }
.tl-desc { margin: 5px 0 6px; font-size: 13px; line-height: 1.65; color: var(--el-text-color-regular); }
.tl-tasks {
  margin: 0; padding-left: 16px; font-size: 12.5px; line-height: 1.9; color: var(--el-text-color-secondary);
  li::marker { color: var(--el-color-primary); }
}
.advice {
  margin-top: 16px; padding: 12px 14px; border-radius: 12px;
  background: color-mix(in srgb, var(--el-color-primary) 6%, transparent);
  h4 { margin: 0 0 6px; font-size: 13px; font-weight: 600; color: var(--el-color-primary); }
  ul { margin: 0; padding-left: 16px; font-size: 12.5px; line-height: 1.85; color: var(--el-text-color-regular); }
}

// 打字光标：内联在文字末尾，纯 opacity 呼吸，不触发布局
.caret {
  display: inline-block; width: 2px; height: 1em; margin-left: 1px; vertical-align: -0.14em;
  background: var(--el-color-primary); animation: blink 1s steps(2, start) infinite;
}
@keyframes blink { 50% { opacity: 0; } }

.typing-bar {
  display: flex; align-items: center; gap: 8px; margin-top: 14px; padding-top: 10px;
  border-top: 1px dashed var(--el-border-color-lighter);
  font-size: 12px; color: var(--el-text-color-secondary);
  .tc-link { margin-left: auto; }
}

// ---------------- 侧栏 ----------------
.tracking-sub { margin: -6px 0 10px; font-size: 11.5px; color: var(--el-text-color-secondary); }
.gate-empty { padding: 26px 10px; text-align: center;
  .gate-icon { font-size: 34px; color: var(--el-text-color-placeholder); }
  p { margin: 10px 0 0; font-size: 12.5px; line-height: 1.7; color: var(--el-text-color-secondary); }
  .gate-sub { margin-top: 4px; font-size: 11.5px; color: var(--el-text-color-placeholder); } }

.kpi-row {
  display: grid; grid-template-columns: repeat(3, 1fr); gap: 8px; margin-bottom: 10px;
  .kpi {
    display: flex; flex-direction: column; align-items: center; gap: 1px; padding: 8px 4px; border-radius: 12px;
    background: var(--el-fill-color-light);
    b { font-size: 17px; line-height: 1.2; color: var(--el-text-color-primary); font-variant-numeric: tabular-nums; }
    span { font-size: 10.5px; color: var(--el-text-color-secondary); }
  }
}

.cal-head {
  display: grid; grid-template-columns: repeat(7, 1fr); gap: 5px; margin-bottom: 4px;
  span { text-align: center; font-size: 10.5px; color: var(--el-text-color-placeholder); }
}
.checkin-grid { display: grid; grid-template-columns: repeat(7, 1fr); gap: 5px; }
.checkin-cell {
  aspect-ratio: 1; display: flex; align-items: center; justify-content: center; border-radius: 8px;
  font-size: 11px; background: var(--el-fill-color-light); color: var(--el-text-color-secondary);
  border: none; cursor: pointer; padding: 0; transition: all 0.16s ease;
  &:hover:not(.done) { background: var(--el-fill-color); color: var(--el-text-color-primary); }
  &.done { background: var(--el-color-primary); color: var(--el-color-white); }
  &.today { outline: 1.5px solid var(--el-color-primary); outline-offset: 1px; }
}
.cal-legend {
  margin: 7px 0 10px; font-size: 10.5px; line-height: 1.5; color: var(--el-text-color-placeholder);
}
.today-summary {
  margin: 8px 0 0; padding: 6px 10px; border-radius: 10px; font-size: 11.5px;
  background: color-mix(in srgb, var(--el-color-success) 9%, transparent); color: var(--el-color-success);
}
.mini-empty { margin: 0; padding: 16px 0; text-align: center; font-size: 12.5px; color: var(--el-text-color-secondary); }
.ck-list {
  list-style: none; margin: 6px 0 0; padding: 0;
  li {
    display: flex; align-items: center; gap: 8px; padding: 7px 0; font-size: 12.5px;
    border-bottom: 1px solid var(--el-border-color-lighter);
    &:last-child { border-bottom: none; }
    .ck-date { color: var(--el-text-color-secondary); font-variant-numeric: tabular-nums; flex-shrink: 0; }
    .ck-key { flex: 1; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; color: var(--el-text-color-regular); }
    .ck-score {
      flex-shrink: 0; padding: 1px 7px; border-radius: 999px; font-size: 10.5px; font-variant-numeric: tabular-nums;
      background: color-mix(in srgb, var(--el-color-warning) 13%, transparent); color: var(--el-color-warning);
    }
    .ck-min { color: var(--el-color-primary); font-variant-numeric: tabular-nums; flex-shrink: 0; }
  }
}

.chip-row {
  display: flex; flex-wrap: wrap; gap: 6px; margin-top: 8px;
}
.chip {
  padding: 3px 10px; border-radius: 999px; border: 1px solid var(--el-border-color-lighter);
  background: var(--el-bg-color); font-size: 11.5px; color: var(--el-text-color-regular);
  cursor: pointer; transition: all 0.15s ease; max-width: 100%;
  overflow: hidden; text-overflow: ellipsis; white-space: nowrap;
  &:hover { border-color: var(--el-color-primary); color: var(--el-color-primary); }
  &.active { border-color: var(--el-color-primary); background: color-mix(in srgb, var(--el-color-primary) 9%, transparent); color: var(--el-color-primary); font-weight: 600; }
}
.label-with-check { display: inline-flex; align-items: center; }
.mock-check { height: auto; margin-right: -6px;
  :deep(.el-checkbox__label) { font-size: 12.5px; color: var(--el-text-color-regular); } }
.edit-hint { color: var(--el-color-warning); }

.full { width: 100%; }
.bl-hint { margin: 0; font-size: 11.5px; line-height: 1.6; color: var(--el-text-color-secondary); }
.target-form :deep(.el-form-item) { margin-bottom: 14px; }
.target-form :deep(.el-form-item__label) { font-size: 12.5px; color: var(--el-text-color-secondary); padding-bottom: 4px; }
.target-form :deep(.el-form-item__content) { display: block; }

// ---------------- 目标弹窗 ----------------
.dlg-hint {
  margin: 0 0 14px; padding: 8px 10px; border-radius: 10px; font-size: 11.5px; line-height: 1.6;
  color: var(--el-text-color-secondary);
  background: color-mix(in srgb, var(--el-color-primary) 6%, transparent);
  border: 1px solid color-mix(in srgb, var(--el-color-primary) 14%, transparent);
}
.field-hint {
  margin: 6px 0 0; font-size: 11px; line-height: 1.55; color: var(--el-text-color-secondary);
  &.warn { color: var(--el-color-warning); }
  &.job-hint {
    margin: 0 0 12px; padding: 8px 10px; border-radius: 10px;
    background: var(--el-fill-color-lighter); color: var(--el-text-color-regular);
  }
}
.kind-group { display: flex; width: 100%;
  :deep(.el-radio-button) { flex: 1; }
  :deep(.el-radio-button__inner) { width: 100%; padding: 7px 0; }
}

@media (max-width: 1100px) {
  .tier-grid { grid-template-columns: 1fr; }
  .plan-layout { grid-template-columns: 1fr; }
}
</style>
