<template>
  <div class="admin-shell is-flow">
    <AdminHero
      title="我的简历"
      subtitle="在线编辑或上传文件创建简历，AI 自动解析为结构化内容，投递时一键引用"
    >
      <template #actions>
        <el-button type="primary" :icon="Plus" @click="handleCreate">新建在线简历</el-button>
      </template>
      <template #stats>
        <AdminStat :value="resumes.length" label="简历总数" />
        <AdminStat :value="pendingCount" label="待审核" tone="warn" />
        <AdminStat :value="approvedCount" label="已通过" tone="ok" />
        <AdminStat :value="defaultResume ? '已设置' : '未设置'" label="默认简历" tone="muted" />
      </template>
    </AdminHero>

    <div class="resume-layout">
      <!-- 左侧：简历列表 -->
      <aside class="resume-list">
        <div class="list-head">
          <span>简历列表</span>
          <em>{{ resumes.length }} 份</em>
        </div>
        <button
          v-for="r in resumes"
          :key="r.id"
          type="button"
          class="resume-card"
          :class="{ active: selectedId === r.id }"
          @click="selectedId = r.id"
        >
          <div class="card-title-row">
            <span class="card-title">{{ r.title }}</span>
            <span v-if="r.isDefault" class="card-tag default">默认</span>
          </div>
          <div class="card-status-row">
            <span class="card-tag" :class="r.source">{{ sourceLabel(r.source) }}</span>
            <span class="card-tag" :class="r.status">{{ statusLabel(r.status) }}</span>
          </div>
          <div class="card-meta-row">
            <span>教育 {{ r.education.length }}</span>
            <span>项目 {{ r.projects.length }}</span>
            <span>技能 {{ r.skills.length }}</span>
            <span class="card-time">{{ r.updatedAt }}</span>
          </div>
        </button>

        <!-- 上传拖拽区 -->
        <div
          class="upload-zone"
          :class="{ dragover: isDragOver, busy: uploadState !== 'idle' }"
          @dragenter.prevent="onDragEnter"
          @dragover.prevent
          @dragleave.prevent="onDragLeave"
          @drop.prevent="onDrop"
          @click="triggerFileInput"
        >
          <input
            ref="fileInputRef"
            type="file"
            accept=".pdf,.doc,.docx"
            class="hidden-file-input"
            @change="onFileInputChange"
          />
          <template v-if="uploadState === 'idle'">
            <el-icon class="upload-icon"><UploadFilled /></el-icon>
            <p class="upload-main-text">拖拽 PDF / Word 到此处</p>
            <p class="upload-sub-text">上传后自动 AI 解析</p>
          </template>
          <template v-else-if="uploadState === 'uploading'">
            <p class="upload-filename">{{ uploadFilename }}</p>
            <el-progress :percentage="uploadProgress" :stroke-width="4" :show-text="false" />
            <p class="upload-status-text">上传中…</p>
          </template>
          <template v-else-if="uploadState === 'parsing'">
            <el-icon class="upload-icon spinning"><Loading /></el-icon>
            <p class="upload-main-text">AI 解析中…</p>
            <p class="upload-sub-text">正在提取结构化信息；扫描件需视觉识别，约 20–40 秒</p>
          </template>
          <template v-else-if="uploadState === 'done'">
            <el-icon class="upload-icon success"><CircleCheckFilled /></el-icon>
            <p class="upload-main-text">解析完成</p>
          </template>
          <template v-else-if="uploadState === 'error'">
            <el-icon class="upload-icon error"><WarningFilled /></el-icon>
            <p class="upload-main-text">{{ uploadError }}</p>
            <p class="upload-sub-text">点击重新上传</p>
          </template>
        </div>
      </aside>

      <!-- 右侧：编辑/预览区 -->
      <section class="resume-detail" v-if="current">
        <!-- 操作栏 -->
        <div class="detail-toolbar">
          <div class="tab-group">
            <button type="button" :class="{ active: mode === 'edit' }" @click="mode = 'edit'">编辑</button>
            <button type="button" :class="{ active: mode === 'preview' }" @click="mode = 'preview'">预览</button>
          </div>
          <div class="toolbar-actions">
            <template v-if="mode === 'preview'">
              <button type="button" class="tool-btn" :disabled="pdfExporting" @click="handlePrint">
                <el-icon><Printer /></el-icon>打印
              </button>
              <button type="button" class="tool-btn" :disabled="pdfExporting" @click="handleDownloadPdf">
                <el-icon><Download /></el-icon>{{ pdfExporting ? "生成中…" : "下载 PDF" }}
              </button>
            </template>
            <button v-if="mode === 'edit'" type="button" class="tool-btn primary" :disabled="saving" @click="handleSave">
              <el-icon><Check /></el-icon>{{ saving ? "保存中…" : "保存" }}
            </button>
            <button v-if="current.status === 'draft'" type="button" class="tool-btn" @click="handleSubmit">
              <el-icon><Promotion /></el-icon>提交审核
            </button>
            <button
              type="button"
              class="tool-btn ai-btn"
              :class="{ 'has-report': typeof aiInfo?.score === 'number' }"
              :disabled="!canRunAi"
              :title="aiBtnTitle"
              @click="openAiReport"
            >
              <el-icon><MagicStick /></el-icon>
              {{ typeof aiInfo?.score === "number" ? `AI 诊断 · ${aiInfo.score} 分` : "AI 建议" }}
            </button>
            <button v-if="!current.isDefault" type="button" class="tool-btn" @click="handleSetPrimary">
              设为默认
            </button>
            <button type="button" class="del-btn" @click="handleDelete">
              <el-icon><Delete /></el-icon>删除
            </button>
          </div>
        </div>

        <!-- 审核结果提示 -->
        <div v-if="current.status === 'approved'" class="review-banner approved">
          <el-icon><CircleCheckFilled /></el-icon>
          <span>审核结果：该简历已通过审核，审核人 {{ current.reviewer ?? "—" }}，可直接用于投递。</span>
        </div>
        <div v-else-if="current.status === 'needs_revision'" class="review-banner revision">
          <el-icon><WarningFilled /></el-icon>
          <span>审核结果：该简历需修改，审核人 {{ current.reviewer ?? "—" }}，意见：{{ current.reviewComment ?? "—" }}</span>
        </div>
        <div v-else class="review-banner pending">
          <el-icon><Clock /></el-icon>
          <span>审核结果：该简历待审核，提交后由就业指导老师审阅。</span>
        </div>

        <!-- AI 解析与诊断 -->
        <div v-if="aiInfo" class="ai-panel">
          <div class="ai-head">
            <span class="ai-title">AI 简历诊断</span>
            <span v-if="typeof aiInfo.score === 'number'" class="ai-score" :class="scoreClass">
              {{ aiInfo.score }} 分
            </span>
            <span v-if="aiInfo.advised_at || aiInfo.parsed_at" class="ai-time">
              {{ (aiInfo.advised_at ?? aiInfo.parsed_at)!.slice(0, 10) }}
            </span>
            <div class="ai-actions">
              <button type="button" class="tool-btn" :disabled="aiLoading" @click="refreshAi">
                <el-icon><MagicStick /></el-icon>{{ aiLoading ? "AI 分析中…" : "生成 / 刷新建议" }}
              </button>
              <button
                v-if="canApplyOptimize"
                type="button"
                class="tool-btn primary"
                :disabled="aiApplying"
                @click="applyOptimize"
              >
                {{ aiApplying ? "应用中…" : "应用 AI 优化" }}
              </button>
            </div>
          </div>
          <p v-if="aiInfo.parse_failed" class="ai-warn">
            <span>{{ parseFailText }}</span>
            <button type="button" class="inline-link" @click="mode = 'edit'">直接编辑内容</button>
            <span>后再生成 AI 建议。</span>
          </p>
          <p v-if="aiInfo.ocr && !aiInfo.parse_failed" class="ai-note">
            这是扫描件，已用视觉模型识别为文字，建议核对姓名、电话等关键信息。
          </p>
          <template v-if="!aiInfo.parse_failed && aiInfo.summary">
            <p class="ai-summary">{{ aiInfo.summary }}</p>
            <div class="ai-panel-foot">
              <span v-if="aiInfo.suggestions?.length" class="ai-count">
                {{ aiInfo.suggestions.length }} 条改进建议
                <i v-if="highCount">· {{ highCount }} 条优先处理</i>
              </span>
              <button type="button" class="inline-link" @click="reportVisible = true">查看完整诊断报告 →</button>
            </div>
          </template>
        </div>

        <!-- ===== 编辑模式 ===== -->
        <template v-if="mode === 'edit'">
          <!-- 简历标题 -->
          <div class="form-block">
            <label class="form-label">简历标题</label>
            <div class="title-input-wrap">
              <input v-model="current.title" class="title-input" :maxlength="100" />
              <span class="char-count">{{ current.title.length }}/100</span>
            </div>
          </div>

          <!-- 简历语言 -->
          <div class="form-block">
            <label class="form-label">简历语言</label>
            <el-select v-model="current.language" size="default" style="width: 160px;">
              <el-option label="中文" value="zh" />
              <el-option label="English" value="en" />
            </el-select>
            <p class="form-hint">切换版式标签，不自动翻译正文；中英文建议分别保存为不同简历。</p>
          </div>

          <!-- 基本信息 -->
          <div class="form-block">
            <label class="form-label">基本信息</label>
            <p class="form-hint">用于简历版式页展示，可不填。</p>
            <div class="basic-grid">
              <div class="basic-field">
                <span class="basic-label">姓名</span>
                <input v-model="current.name" class="basic-input" />
              </div>
              <div class="basic-field">
                <span class="basic-label">职位</span>
                <input v-model="current.intent[0]" class="basic-input" />
              </div>
              <div class="basic-field">
                <span class="basic-label">电话</span>
                <input v-model="current.phone" class="basic-input" />
              </div>
              <div class="basic-field">
                <span class="basic-label">邮箱</span>
                <input v-model="current.email" class="basic-input" />
              </div>
            </div>
          </div>

          <!-- 内容顺序：支持拖拽 + 按钮 -->
          <div class="form-block">
            <div class="block-head-row">
              <label class="form-label">内容顺序</label>
              <button type="button" class="link-btn" @click="resetOrder">恢复默认顺序</button>
            </div>
            <p class="form-hint">基本信息固定在顶部；拖拽行或用按钮调整顺序，调整后点「保存」生效。</p>
            <div class="order-list">
              <div
                v-for="(sec, idx) in sectionOrder"
                :key="sec"
                class="order-item"
                :class="{
                  fixed: idx === 0,
                  dragging: dragIdx === idx,
                  'drag-over': overIdx === idx && dragIdx !== idx
                }"
                :draggable="idx > 0"
                @dragstart="onOrderDragStart(idx, $event)"
                @dragover.prevent="overIdx = idx"
                @dragleave="overIdx = -1"
                @drop.prevent="onOrderDrop(idx)"
                @dragend="dragIdx = -1; overIdx = -1"
              >
                <el-icon class="order-grip"><Rank /></el-icon>
                <span class="order-idx">{{ idx + 1 }}</span>
                <span class="order-name">{{ sectionLabel(sec) }}</span>
                <div class="order-btns">
                  <button type="button" class="order-btn" :disabled="idx <= 1" @click="moveTop(idx)">置顶</button>
                  <button type="button" class="order-btn" :disabled="idx <= 1" @click="moveSection(idx, -1)">上移</button>
                  <button type="button" class="order-btn" :disabled="idx === sectionOrder.length - 1" @click="moveSection(idx, 1)">下移</button>
                </div>
              </div>
            </div>
          </div>

          <!-- 分区编辑：按「内容顺序」渲染，与预览一致 -->
          <template v-for="(sec, sIdx) in movableSections" :key="sec">
            <!-- 教育经历 -->
            <div v-if="sec === 'edu'" class="form-block">
              <div class="block-head-row">
                <label class="form-label">{{ sectionLabel(sec) }}</label>
                <div class="block-order-btns">
                  <button type="button" class="order-btn" :disabled="sIdx + 1 <= 1" @click="moveSection(sIdx + 1, -1)">上移</button>
                  <button type="button" class="order-btn" :disabled="sIdx + 1 >= sectionOrder.length - 1" @click="moveSection(sIdx + 1, 1)">下移</button>
                  <button type="button" class="link-btn" @click="addEdu">+ 添加</button>
                </div>
              </div>
              <p v-if="!current.education.length" class="form-hint">还没有内容，点右上角「+ 添加」开始填写。</p>
              <div v-for="(edu, i) in current.education" :key="i" class="entry-editor">
                <div class="entry-grid">
                  <div class="basic-field"><span class="basic-label">学校</span><input v-model="edu.school" class="basic-input" placeholder="XX大学" /></div>
                  <div class="basic-field"><span class="basic-label">专业</span><input v-model="edu.major" class="basic-input" placeholder="软件工程" /></div>
                  <div class="basic-field"><span class="basic-label">学历</span><input v-model="edu.degree" class="basic-input" placeholder="本科 / 硕士" /></div>
                  <div class="basic-field"><span class="basic-label">时间段</span><input v-model="edu.range" class="basic-input" placeholder="2023.09 - 2027.06" /></div>
                  <div class="basic-field"><span class="basic-label">GPA（选填）</span><input v-model="edu.gpa" class="basic-input" placeholder="3.6 / 4.0" /></div>
                </div>
                <button type="button" class="entry-del" @click="removeEdu(i)">删除本条</button>
              </div>
            </div>

            <!-- 实践与实习经历 -->
            <div v-else-if="sec === 'practice'" class="form-block">
              <div class="block-head-row">
                <label class="form-label">{{ sectionLabel(sec) }}</label>
                <div class="block-order-btns">
                  <button type="button" class="order-btn" :disabled="sIdx + 1 <= 1" @click="moveSection(sIdx + 1, -1)">上移</button>
                  <button type="button" class="order-btn" :disabled="sIdx + 1 >= sectionOrder.length - 1" @click="moveSection(sIdx + 1, 1)">下移</button>
                  <button type="button" class="link-btn" @click="addPractice">+ 添加</button>
                </div>
              </div>
              <p v-if="!current.practice.length" class="form-hint">还没有内容，点右上角「+ 添加」开始填写。</p>
              <div v-for="(p, i) in current.practice" :key="i" class="entry-editor">
                <div class="entry-grid">
                  <div class="basic-field"><span class="basic-label">单位</span><input v-model="p.org" class="basic-input" placeholder="XX公司 / XX社团" /></div>
                  <div class="basic-field"><span class="basic-label">角色</span><input v-model="p.role" class="basic-input" placeholder="实习生 / 部长" /></div>
                  <div class="basic-field"><span class="basic-label">时间段</span><input v-model="p.range" class="basic-input" placeholder="2024.07 - 2024.09" /></div>
                </div>
                <textarea v-model="p.desc" class="entry-textarea" rows="3" placeholder="工作内容与成果（支持换行）"></textarea>
                <button type="button" class="entry-del" @click="removePractice(i)">删除本条</button>
              </div>
            </div>

            <!-- 项目经历 -->
            <div v-else-if="sec === 'project'" class="form-block">
              <div class="block-head-row">
                <label class="form-label">{{ sectionLabel(sec) }}</label>
                <div class="block-order-btns">
                  <button type="button" class="order-btn" :disabled="sIdx + 1 <= 1" @click="moveSection(sIdx + 1, -1)">上移</button>
                  <button type="button" class="order-btn" :disabled="sIdx + 1 >= sectionOrder.length - 1" @click="moveSection(sIdx + 1, 1)">下移</button>
                  <button type="button" class="link-btn" @click="addProject">+ 添加</button>
                </div>
              </div>
              <p v-if="!current.projects.length" class="form-hint">还没有内容，点右上角「+ 添加」开始填写。</p>
              <div v-for="(proj, i) in current.projects" :key="i" class="entry-editor">
                <div class="entry-grid">
                  <div class="basic-field"><span class="basic-label">项目名称</span><input v-model="proj.name" class="basic-input" placeholder="校园二手交易平台" /></div>
                  <div class="basic-field"><span class="basic-label">担任角色</span><input v-model="proj.role" class="basic-input" placeholder="前端负责人" /></div>
                  <div class="basic-field"><span class="basic-label">时间段</span><input v-model="proj.range" class="basic-input" placeholder="2024.03 - 2024.06" /></div>
                  <div class="basic-field"><span class="basic-label">技术栈（用 / 分隔）</span>
                    <input
                      class="basic-input"
                      placeholder="Vue3 / TypeScript / Node"
                      :value="proj.stack.join(' / ')"
                      @input="proj.stack = ($event.target as HTMLInputElement).value.split(/\s*[/，,]\s*/).filter(Boolean)"
                    />
                  </div>
                </div>
                <textarea v-model="proj.desc" class="entry-textarea" rows="3" placeholder="项目描述与你的贡献、成果（支持换行）"></textarea>
                <button type="button" class="entry-del" @click="removeProject(i)">删除本条</button>
              </div>
            </div>

            <!-- 技能 -->
            <div v-else-if="sec === 'skills'" class="form-block">
              <div class="block-head-row">
                <label class="form-label">{{ sectionLabel(sec) }}</label>
                <div class="block-order-btns">
                  <button type="button" class="order-btn" :disabled="sIdx + 1 <= 1" @click="moveSection(sIdx + 1, -1)">上移</button>
                  <button type="button" class="order-btn" :disabled="sIdx + 1 >= sectionOrder.length - 1" @click="moveSection(sIdx + 1, 1)">下移</button>
                </div>
              </div>
              <div class="skill-editor">
                <span v-for="(s, i) in current.skills" :key="s" class="skill-chip">
                  {{ s }}
                  <button type="button" class="skill-x" @click="removeSkill(i)">×</button>
                </span>
                <input
                  v-model="skillInput"
                  class="basic-input skill-input"
                  placeholder="输入技能后回车添加"
                  @keydown.enter.prevent="addSkill"
                />
              </div>
            </div>
          </template>
        </template>

        <!-- ===== 预览模式（PDF 风格文档） ===== -->
        <template v-else>
          <div class="paper-sheet" id="resume-paper">
            <div class="paper-header">
              <h1 class="paper-name">{{ current.name || current.title }}</h1>
              <p v-if="current.intent.length" class="paper-intent">{{ current.intent.join(" / ") }}</p>
              <div class="paper-contact">
                <span v-if="current.phone">{{ current.phone }}</span>
                <span v-if="current.phone && current.email"> | </span>
                <span v-if="current.email">{{ current.email }}</span>
              </div>
            </div>

            <template v-for="sec in visibleSections" :key="sec">
              <section v-if="sec === 'edu'" class="paper-section">
                <h2 class="paper-section-title">教育经历</h2>
                <div v-for="edu in current.education" :key="edu.school" class="paper-entry">
                  <div class="paper-entry-head">
                    <span class="paper-entry-title">{{ edu.school }} · {{ edu.major }} · {{ edu.degree }}</span>
                    <span class="paper-entry-time">{{ edu.range }}</span>
                  </div>
                  <p v-if="edu.gpa" class="paper-entry-detail">GPA {{ edu.gpa }}</p>
                </div>
              </section>

              <section v-else-if="sec === 'practice'" class="paper-section">
                <h2 class="paper-section-title">实践与实习经历</h2>
                <div v-for="p in current.practice" :key="p.org" class="paper-entry">
                  <div class="paper-entry-head">
                    <span class="paper-entry-title">{{ p.org }}</span>
                    <span class="paper-entry-time">{{ p.range }}</span>
                  </div>
                  <p v-if="p.role" class="paper-entry-role">{{ p.role }}</p>
                  <p v-if="p.desc" class="paper-entry-detail">{{ p.desc }}</p>
                </div>
              </section>

              <section v-else-if="sec === 'project'" class="paper-section">
                <h2 class="paper-section-title">项目经历</h2>
                <div v-for="proj in current.projects" :key="proj.name" class="paper-entry">
                  <div class="paper-entry-head">
                    <span class="paper-entry-title">{{ proj.name }}</span>
                    <span class="paper-entry-time">{{ proj.range }}</span>
                  </div>
                  <p v-if="proj.role" class="paper-entry-role">{{ proj.role }}</p>
                  <p v-if="proj.desc" class="paper-entry-detail">{{ proj.desc }}</p>
                  <div v-if="proj.stack.length" class="paper-stack">
                    <span class="paper-stack-label">技术栈：</span>
                    <span>{{ proj.stack.join(" / ") }}</span>
                  </div>
                </div>
              </section>

              <section v-else-if="sec === 'skills'" class="paper-section">
                <h2 class="paper-section-title">技能</h2>
                <div class="paper-skills">
                  <span v-for="s in current.skills" :key="s" class="paper-skill-chip">{{ s }}</span>
                </div>
              </section>
            </template>
          </div>
        </template>
      </section>
    </div>

    <!-- AI 诊断报告：评分 / 维度 / 分级建议 / 缺失关键词 -->
    <el-dialog v-model="reportVisible" width="820px" top="6vh" class="ai-report-dialog">
      <template #header>
        <div class="rd-head">
          <span class="rd-title">AI 简历诊断</span>
          <span v-if="aiInfo?.advised_at" class="rd-time">生成于 {{ aiInfo.advised_at.slice(0, 10) }}</span>
        </div>
      </template>

      <div v-if="aiInfo" class="rd-body">
        <div class="rd-top">
          <div class="rd-score" :class="scoreClass">
            <span class="rd-num">{{ typeof aiInfo.score === "number" ? aiInfo.score : "—" }}</span>
            <span class="rd-unit">分</span>
            <span class="rd-label">综合竞争力</span>
          </div>
          <div class="rd-summary">
            <p>{{ aiInfo.summary }}</p>
            <div v-if="dimensions.length" class="rd-dims">
              <div v-for="d in dimensions" :key="d.key" class="rd-dim">
                <span class="rd-dim-name">{{ d.label }}</span>
                <div class="rd-dim-bar"><i :class="d.tone" :style="{ width: d.value + '%' }"></i></div>
                <span class="rd-dim-val">{{ d.value }}</span>
              </div>
            </div>
            <p v-else class="rd-dim-empty">本次诊断未返回分项评分，重新生成可获取更细的四维分析。</p>
          </div>
        </div>

        <div v-if="aiInfo.highlights?.length" class="rd-block">
          <h4>做得好的地方</h4>
          <ul class="rd-highlights">
            <li v-for="(item, i) in aiInfo.highlights" :key="i">{{ item }}</li>
          </ul>
        </div>

        <div v-if="sortedSuggestions.length" class="rd-block">
          <h4>改进建议 <span class="rd-sub">按优先级排序，先改「重点」</span></h4>
          <ol class="rd-suggests">
            <li v-for="(sg, i) in sortedSuggestions" :key="i" :class="sg.severity">
              <span class="rd-sev">{{ sevLabel(sg.severity) }}</span>
              <div class="rd-sg-body">
                <strong>{{ sg.title }}</strong>
                <p>{{ sg.detail }}</p>
              </div>
            </li>
          </ol>
        </div>

        <div v-if="aiInfo.missing_keywords?.length" class="rd-block">
          <h4>可能缺失的关键词 <span class="rd-sub">对照目标岗位自查，真实具备再写</span></h4>
          <div class="rd-keywords">
            <span v-for="k in aiInfo.missing_keywords" :key="k">{{ k }}</span>
          </div>
        </div>
      </div>

      <template #footer>
        <div class="rd-foot">
          <span class="rd-foot-tip">诊断基于当前正文；改完内容可重新生成。</span>
          <div class="rd-foot-btns">
            <el-button size="small" :loading="aiLoading" @click="refreshAi">重新诊断</el-button>
            <el-button v-if="canApplyOptimize" size="small" type="primary" :loading="aiApplying" @click="applyOptimize">
              应用 AI 优化稿
            </el-button>
          </div>
        </div>
      </template>
    </el-dialog>
  </div>
</template>

<script setup lang="ts">
import { ref, computed, onMounted, watch } from "vue";
import { Plus, Delete, CircleCheckFilled, WarningFilled, Clock, UploadFilled, Loading, Printer, Promotion, Download, MagicStick, Check, Rank } from "@element-plus/icons-vue";
import { ElMessage, ElMessageBox } from "element-plus";
import AdminHero from "@/components/admin/AdminHero.vue";
import AdminStat from "@/components/admin/AdminStat.vue";
import html2canvas from "html2canvas-pro";
import { jsPDF } from "jspdf";
import { useI18n } from "vue-i18n";
import { myResumeApi, type MyResume } from "@/api/mine/resumes.ts";

const { t } = useI18n();

type ResumeStatus = "approved" | "pending" | "needs_revision" | "draft";

/** content.ai：AI 解析与诊断结果 */
interface AiSuggestion {
  severity: "high" | "medium" | "low" | string;
  title: string;
  detail: string;
}
interface AiInfo {
  score?: number | null;
  summary?: string;
  /** 四维评分（0~100）：完整度 / 成果量化 / 岗位匹配 / 表达规范 */
  dimensions?: Partial<Record<"complete" | "impact" | "match" | "clarity", number>> | null;
  highlights?: string[];
  missing_keywords?: string[];
  suggestions?: AiSuggestion[];
  optimized_sections?: Array<{ title: string; items: unknown[] }> | null;
  parsed_at?: string;
  advised_at?: string;
  parse_failed?: boolean;
  /** 失败原因码：SCANNED_PDF / SCANNED_PDF_NO_OCR / LEGACY_DOC / BAD_FILE … */
  error_code?: string;
  /** 扫描件已用视觉模型识别 */
  ocr?: boolean;
  detail?: string;
}

interface Resume {
  id: string;
  title: string;
  status: ResumeStatus;
  source: "edit" | "upload";
  isDefault: boolean;
  language: string;
  updatedAt: string;
  reviewer: string | null;
  reviewComment: string | null;
  name: string;
  phone: string;
  email: string;
  intent: string[];
  education: { school: string; major: string; degree: string; range: string; gpa: string }[];
  practice: { org: string; role: string; range: string; desc: string }[];
  projects: { name: string; role: string; range: string; desc: string; stack: string[] }[];
  skills: string[];
  /** AI 解析与诊断（无则 null） */
  ai: AiInfo | null;
}

/** 将后端 MyResume 映射为 UI Resume，解析 content jsonb 的 sections */
const mapResume = (r: MyResume): Resume => {
  const sections = (r.content?.sections as Array<{ title?: string; items?: unknown[] }> | undefined) ?? [];
  const findSection = (keywords: string[]) =>
    sections.find(s => keywords.some(k => (s.title ?? "").includes(k)));

  const basic = findSection(["基本信息", "basic"]);
  const basicItems = (basic?.items as string[] | undefined) ?? [];
  const edu = findSection(["教育", "education"]);
  const practice = findSection(["实践", "实习", "practice"]);
  const project = findSection(["项目", "project"]);
  const skills = findSection(["技能", "skill"]);

  return {
    id: r.id,
    title: r.title,
    status: r.status as ResumeStatus,
    source: r.source === "online" ? "edit" : "upload",
    isDefault: r.is_primary,
    language: r.template.startsWith("en") ? "en" : "zh",
    updatedAt: r.updated_at.slice(0, 10),
    reviewer: r.reviewer_name,
    reviewComment: r.review_comment,
    name: r.student_name,
    phone: basicItems[1] ?? "",
    email: basicItems[2] ?? "",
    intent: [basicItems[3] ?? ""].filter(Boolean).map(x => x.replace(/^求职意向[:：]\s*/, "")),
    education: (edu?.items as Array<{ school?: string; major?: string; degree?: string; range?: string; gpa?: string }> | undefined ?? []).map(e => ({
      school: e.school ?? "", major: e.major ?? "", degree: e.degree ?? "",
      range: e.range ?? "", gpa: e.gpa ?? "",
    })),
    practice: (practice?.items as Array<{ org?: string; role?: string; range?: string; desc?: string }> | undefined ?? []).map(p => ({
      org: p.org ?? "", role: p.role ?? "", range: p.range ?? "", desc: p.desc ?? "",
    })),
    projects: (project?.items as Array<{ name?: string; role?: string; range?: string; desc?: string; stack?: string[] }> | undefined ?? []).map(p => ({
      name: p.name ?? "", role: p.role ?? "", range: p.range ?? "", desc: p.desc ?? "",
      stack: p.stack ?? [],
    })),
    skills: (skills?.items as string[] | undefined) ?? [],
    ai: ((r.content?.ai as AiInfo | undefined) ?? null),
  };
};

const resumes = ref<Resume[]>([]);
/** 原始 content jsonb（应用 AI 优化时需要原样保留其他键） */
const rawContentById = ref<Record<string, Record<string, unknown>>>({});
const loading = ref(false);
const selectedId = ref("");
const current = computed(() => resumes.value.find(r => r.id === selectedId.value));
const mode = ref<"edit" | "preview">("edit");

const pendingCount = computed(() => resumes.value.filter(r => r.status === "pending").length);
const approvedCount = computed(() => resumes.value.filter(r => r.status === "approved").length);
const defaultResume = computed(() => resumes.value.find(r => r.isDefault));

const loadResumes = async () => {
  loading.value = true;
  try {
    const list = await myResumeApi.list();
    rawContentById.value = Object.fromEntries(list.map(r => [r.id, r.content]));
    resumes.value = list.map(mapResume);
    if (resumes.value.length && !selectedId.value) {
      selectedId.value = resumes.value[0]!.id;
    }
  } catch {
    ElMessage.error("加载简历列表失败，请稍后重试");
  } finally {
    loading.value = false;
  }
};

onMounted(loadResumes);

const defaultOrder = ["basic", "edu", "practice", "project", "skills"];
const sectionOrder = ref([...defaultOrder]);

const statusLabel = (s: ResumeStatus) => {
  const map: Record<ResumeStatus, string> = {
    draft: "草稿",
    approved: "已通过",
    pending: "待审核",
    needs_revision: "需修改",
  };
  return map[s] ?? s;
};
const sourceLabel = (s: string) => s === "edit" ? "在线编辑" : "文件上传";
const sectionLabel = (sec: string) => {
  const map: Record<string, string> = {
    basic: t("views.portal.resume.basic"),
    edu: t("views.portal.resume.edu"),
    practice: t("views.portal.resume.practice"),
    project: t("views.portal.resume.project"),
    skills: t("views.portal.resume.skills"),
  };
  return map[sec] ?? sec;
};

/** 基本信息固定在首位，其余分区从索引 1 起排序 */
const FIRST_MOVABLE = 1;
const moveSection = (idx: number, dir: number) => {
  const target = idx + dir;
  if (target < FIRST_MOVABLE || target >= sectionOrder.value.length) return;
  const arr = sectionOrder.value;
  const tmp = arr[idx]!;
  arr[idx] = arr[target]!;
  arr[target] = tmp;
};

/** 置顶：移到「基本信息」之后，而不是排到它前面 */
const moveTop = (idx: number) => {
  if (idx <= FIRST_MOVABLE) return;
  const arr = sectionOrder.value;
  const [item] = arr.splice(idx, 1);
  if (item) arr.splice(FIRST_MOVABLE, 0, item);
};

const resetOrder = () => { sectionOrder.value = [...defaultOrder]; };

/** 除基本信息外的分区（编辑区按此顺序渲染，与预览一致） */
const movableSections = computed(() => sectionOrder.value.filter(k => k !== "basic"));

/* ---------- 内容顺序：拖拽排序 ---------- */
const dragIdx = ref(-1);
const overIdx = ref(-1);

const onOrderDragStart = (idx: number, e: DragEvent) => {
  dragIdx.value = idx;
  e.dataTransfer?.setData("text/plain", String(idx));
  if (e.dataTransfer) e.dataTransfer.effectAllowed = "move";
};

const onOrderDrop = (idx: number) => {
  const from = dragIdx.value;
  if (from >= FIRST_MOVABLE && idx >= FIRST_MOVABLE && from !== idx) {
    const arr = sectionOrder.value;
    const [item] = arr.splice(from, 1);
    if (item) arr.splice(idx, 0, item);
  }
  dragIdx.value = -1;
  overIdx.value = -1;
};

/* ---------- 分区编辑：条目增删 ---------- */
const addEdu = () => current.value?.education.push({ school: "", major: "", degree: "", range: "", gpa: "" });
const removeEdu = (i: number) => current.value?.education.splice(i, 1);
const addPractice = () => current.value?.practice.push({ org: "", role: "", range: "", desc: "" });
const removePractice = (i: number) => current.value?.practice.splice(i, 1);
const addProject = () => current.value?.projects.push({ name: "", role: "", range: "", desc: "", stack: [] });
const removeProject = (i: number) => current.value?.projects.splice(i, 1);

const skillInput = ref("");
const addSkill = () => {
  const v = skillInput.value.trim();
  if (v && current.value && !current.value.skills.includes(v)) current.value.skills.push(v);
  skillInput.value = "";
};
const removeSkill = (i: number) => current.value?.skills.splice(i, 1);

/** 各分区是否有内容（用于预览只渲染有内容的分区） */
const sectionHasContent = (key: string) => {
  const cur = current.value;
  if (!cur) return false;
  if (key === "edu") return cur.education.length > 0;
  if (key === "practice") return cur.practice.length > 0;
  if (key === "project") return cur.projects.length > 0;
  if (key === "skills") return cur.skills.length > 0;
  return false;
};
const visibleSections = computed(() =>
  sectionOrder.value.filter(key => key !== "basic" && sectionHasContent(key))
);

/** 读回简历里保存的顺序；缺失的部分按默认顺序补齐 */
const syncOrder = () => {
  const id = current.value?.id;
  const raw = id ? rawContentById.value[id] ?? {} : {};
  const saved = Array.isArray(raw.section_order)
    ? raw.section_order.filter((x): x is string => typeof x === "string" && defaultOrder.includes(x))
    : [];
  sectionOrder.value = saved.length
    ? [...saved, ...defaultOrder.filter(k => !saved.includes(k))]
    : [...defaultOrder];
};

watch(() => current.value?.id, syncOrder, { immediate: true });

const handleCreate = async () => {
  try {
    const created = await myResumeApi.create("未命名简历");
    resumes.value.unshift(mapResume(created));
    selectedId.value = created.id;
    mode.value = "edit";
    ElMessage.success("已创建新简历");
  } catch { /* 拦截器已提示 */ }
};

const handleDelete = async () => {
  if (!current.value) return;
  try {
    await ElMessageBox.confirm(`确定删除《${current.value.title}》？此操作不可恢复。`, "删除简历", {
      confirmButtonText: "删除", cancelButtonText: "取消", type: "warning",
    });
  } catch { return; }
  try {
    await myResumeApi.remove(current.value.id);
    const delId = current.value.id;
    resumes.value = resumes.value.filter(r => r.id !== delId);
    selectedId.value = resumes.value[0]?.id ?? "";
    ElMessage.success("已删除");
  } catch { /* 拦截器已提示 */ }
};

const handleSetPrimary = async () => {
  if (!current.value) return;
  try {
    await myResumeApi.setPrimary(current.value.id);
    const primId = current.value.id;
    resumes.value.forEach(r => { r.isDefault = r.id === primId; });
    ElMessage.success("已设为默认简历");
  } catch { /* 拦截器已提示 */ }
};

/** 编辑区 → 结构化 sections（按「内容顺序」排序；标题与后端归一化的五个分区一致） */
const buildSections = () => {
  const cur = current.value;
  if (!cur) return [];
  const basic = [
    cur.name ? `姓名：${cur.name}` : "",
    cur.phone,
    cur.email,
    cur.intent[0] ? `求职意向：${cur.intent[0]}` : ""
  ].filter((item, i) => (i === 0 ? item !== "" : !!item));
  const byKey: Record<string, { title: string; items: unknown[] }> = {
    basic: { title: "基本信息", items: basic },
    edu: { title: "教育经历", items: cur.education },
    practice: { title: "实践与实习经历", items: cur.practice },
    project: { title: "项目经历", items: cur.projects },
    skills: { title: "技能", items: cur.skills }
  };
  return sectionOrder.value
    .map(key => byKey[key])
    .filter(Boolean)
    .filter(s => s!.title === "基本信息" || s!.items.length > 0);
};

const handleSave = async () => {
  const cur = current.value;
  if (!cur || saving.value) return;
  saving.value = true;
  try {
    const raw = rawContentById.value[cur.id] ?? {};
    const wasReviewed = cur.status === "pending" || cur.status === "approved";
    const updated = await myResumeApi.update(cur.id, cur.title, {
      ...raw,
      sections: buildSections(),
      section_order: sectionOrder.value
    });
    replaceCurrent(updated);
    ElMessage.success(wasReviewed
      ? "已保存；正文有改动，简历已回到草稿，需重新提交审核"
      : "已保存");
  } catch {
    /* 拦截器已提示 */
  } finally {
    saving.value = false;
  }
};

const handleSubmit = async () => {
  if (!current.value) return;
  try {
    const updated = await myResumeApi.submit(current.value.id);
    const idx = resumes.value.findIndex(r => r.id === updated.id);
    if (idx >= 0) resumes.value[idx] = mapResume(updated);
    ElMessage.success("已提交审核，等待老师审阅");
  } catch { /* 拦截器已提示 */ }
};

const handlePrint = () => window.print();

/* ---------- AI 诊断 ---------- */
const aiInfo = computed<AiInfo | null>(() => current.value?.ai ?? null);
const aiLoading = ref(false);
const aiApplying = ref(false);
const reportVisible = ref(false);
const saving = ref(false);

/** 是否允许触发/重跑 AI 诊断：后端只接受草稿与需修改状态 */
const canRunAi = computed(() => {
  const cur = current.value;
  if (!cur) return false;
  if (typeof aiInfo.value?.score === "number") return true;
  return cur.status === "draft" || cur.status === "needs_revision";
});
const aiBtnTitle = computed(() => {
  if (typeof aiInfo.value?.score === "number") return "查看 AI 简历诊断报告";
  if (canRunAi.value) return "让 AI 按 HR 视角诊断这份简历";
  return "已提交审核的简历不能重新诊断：需要修改请等老师退回，或新建一份简历";
});

/** 四维评分 → 展示项（缺失的维度直接跳过，不显示 0 分） */
const DIM_META: { key: "complete" | "impact" | "match" | "clarity"; label: string }[] = [
  { key: "complete", label: "信息完整度" },
  { key: "impact", label: "成果量化" },
  { key: "match", label: "岗位匹配" },
  { key: "clarity", label: "表达规范" }
];
const dimensions = computed(() => {
  const src = aiInfo.value?.dimensions ?? {};
  return DIM_META.flatMap(({ key, label }) => {
    const value = src[key];
    if (typeof value !== "number") return [];
    return [{ key, label, value: Math.max(0, Math.min(100, Math.round(value))), tone: value >= 80 ? "good" : value >= 60 ? "mid" : "low" }];
  });
});

const SEV_WEIGHT: Record<string, number> = { high: 0, medium: 1, low: 2 };
const sortedSuggestions = computed(() =>
  [...(aiInfo.value?.suggestions ?? [])].sort((a, b) => (SEV_WEIGHT[a.severity] ?? 1) - (SEV_WEIGHT[b.severity] ?? 1))
);
const highCount = computed(() => (aiInfo.value?.suggestions ?? []).filter(x => x.severity === "high").length);

const scoreClass = computed(() => {
  const s = aiInfo.value?.score;
  if (typeof s !== "number") return "";
  return s >= 80 ? "good" : s >= 60 ? "mid" : "low";
});
const sevLabel = (sev: string) =>
  sev === "high" ? "重点" : sev === "low" ? "锦上添花" : "建议";

/** 解析失败的原因码 → 可执行引导（不同坑给不同的填法） */
const PARS_FAIL_TEXT: Record<string, string> = {
  SCANNED_PDF_NO_OCR:
    "这是扫描版 PDF（整页是图片，没有文字层）。请用 Word 另存为 PDF 后重新上传，或上传 .docx；也可以",
  SCANNED_PDF_OCR_FAILED:
    "扫描件识别失败（图片太模糊或识别服务暂时不可用）。请上传可复制文字的 PDF / .docx，或",
  SCANNED_PDF: "这是扫描版 PDF，服务端没能读到文字。请上传可复制文字的 PDF / .docx，或",
  LEGACY_DOC:
    "旧版 .doc 里没读到可用文字（格式老旧或已加密）。请用 Word 打开后「另存为 .docx」再上传，或",
  BAD_FILE: "文件损坏或不是有效的 Word / PDF。请重新导出后上传，或",
  ENCRYPTED_PDF: "PDF 设了打开密码。请取消密码后重新上传，或",
  EMPTY_TEXT: "文件里没有正文（可能是空文档或纯图片）。请上传有文字的版本，或",
};
const parseFailText = computed(() => {
  const info = aiInfo.value;
  if (!info?.parse_failed) return "";
  const hint = info.error_code ? PARS_FAIL_TEXT[info.error_code] : undefined;
  return hint ?? `AI 解析失败：${info.detail ?? "未知原因"}。也可以`;
});

const canApplyOptimize = computed(() => {
  const info = aiInfo.value;
  if (!info?.optimized_sections?.length) return false;
  return current.value?.status === "draft" || current.value?.status === "needs_revision";
});

/** 更新列表里当前简历（mapResume 重建响应式） */
const replaceCurrent = (updated: MyResume) => {
  rawContentById.value = { ...rawContentById.value, [updated.id]: updated.content };
  const idx = resumes.value.findIndex(r => r.id === updated.id);
  if (idx >= 0) resumes.value[idx] = mapResume(updated);
};

const refreshAi = async () => {
  if (!current.value || aiLoading.value) return;
  aiLoading.value = true;
  try {
    const updated = await myResumeApi.aiReview(current.value.id);
    replaceCurrent(updated);
    ElMessage.success("AI 建议已生成");
  } catch {
    /* 拦截器已提示具体原因（如内容为空 / AI 服务不可用） */
  } finally {
    aiLoading.value = false;
  }
};

/** 点「AI 建议」：已有报告直接打开，没有则先诊断再打开 */
const openAiReport = async () => {
  if (!current.value) return;
  if (typeof aiInfo.value?.score === "number") {
    reportVisible.value = true;
    return;
  }
  if (!canRunAi.value) {
    ElMessage.warning(aiBtnTitle.value);
    return;
  }
  await refreshAi();
  if (typeof aiInfo.value?.score === "number") reportVisible.value = true;
};

const applyOptimize = async () => {
  const info = aiInfo.value;
  const cur = current.value;
  if (!cur || !info?.optimized_sections?.length || aiApplying.value) return;
  try {
    await ElMessageBox.confirm("将用 AI 优化稿覆盖当前正文（可在编辑模式继续微调），确定应用？", "应用 AI 优化", {
      confirmButtonText: "应用", cancelButtonText: "取消", type: "info",
    });
  } catch { return; }
  aiApplying.value = true;
  try {
    const raw = rawContentById.value[cur.id] ?? {};
    const newContent = {
      ...raw,
      sections: info.optimized_sections,
      ai: { ...info, optimized_sections: null, applied_at: new Date().toISOString() },
    };
    const updated = await myResumeApi.update(cur.id, cur.title, newContent);
    replaceCurrent(updated);
    ElMessage.success("已应用 AI 优化，可在编辑模式继续微调");
  } catch {
    /* 拦截器已提示 */
  } finally {
    aiApplying.value = false;
  }
};

/* ---------- 下载 PDF（html2canvas + jsPDF，A4 多页切分） ---------- */
const pdfExporting = ref(false);

const handleDownloadPdf = async () => {
  const el = document.getElementById("resume-paper");
  if (!el || pdfExporting.value) return;
  pdfExporting.value = true;
  try {
    const canvas = await html2canvas(el, { scale: 2, backgroundColor: "#ffffff", useCORS: true });
    const pdf = new jsPDF({ unit: "mm", format: "a4", orientation: "portrait" });
    const pageW = 210, pageH = 297;
    const imgH = (canvas.height * pageW) / canvas.width;
    const img = canvas.toDataURL("image/jpeg", 0.95);
    // 逐页偏移绘制：超出 A4 高度的部分切到下一页
    let rendered = 0;
    while (rendered < imgH - 1) {
      pdf.addImage(img, "JPEG", 0, -rendered, pageW, imgH);
      rendered += pageH;
      if (rendered < imgH - 1) pdf.addPage();
    }
    const filename = `${(current.value?.name || current.value?.title || "简历").replace(/[\\/:*?"<>|]/g, "_")}.pdf`;
    pdf.save(filename);
    ElMessage.success("PDF 已下载");
  } catch {
    ElMessage.error("生成 PDF 失败，请重试或改用打印");
  } finally {
    pdfExporting.value = false;
  }
};

/* ---------- 拖拽上传 ---------- */
type UploadState = "idle" | "uploading" | "parsing" | "done" | "error";
const uploadState = ref<UploadState>("idle");
const uploadProgress = ref(0);
const uploadFilename = ref("");
const uploadError = ref("");
const isDragOver = ref(false);
const fileInputRef = ref<HTMLInputElement | null>(null);

const ACCEPTED_EXT = [".pdf", ".doc", ".docx"];
const MAX_SIZE = 10 * 1024 * 1024;

const validateFile = (file: File): string | null => {
  const ext = "." + (file.name.split(".").pop() ?? "").toLowerCase();
  if (!ACCEPTED_EXT.includes(ext)) return "仅支持 PDF / Word 文件";
  if (file.size > MAX_SIZE) return "文件不能超过 10MB";
  return null;
};

const triggerFileInput = () => {
  if (uploadState.value === "uploading" || uploadState.value === "parsing") return;
  fileInputRef.value?.click();
};

const onFileInputChange = (e: Event) => {
  const target = e.target as HTMLInputElement;
  const file = target.files?.[0];
  if (file) doUpload(file);
  target.value = "";
};

const onDragEnter = () => {
  if (uploadState.value === "idle" || uploadState.value === "error") isDragOver.value = true;
};
const onDragLeave = () => { isDragOver.value = false; };
const onDrop = (e: DragEvent) => {
  isDragOver.value = false;
  if (uploadState.value === "uploading" || uploadState.value === "parsing") return;
  const file = e.dataTransfer?.files[0];
  if (file) doUpload(file);
};

const doUpload = async (file: File) => {
  const err = validateFile(file);
  if (err) { ElMessage.warning(err); return; }

  uploadFilename.value = file.name;
  uploadProgress.value = 0;
  uploadState.value = "uploading";

  try {
    const created = await myResumeApi.upload(file, (pct) => {
      uploadProgress.value = pct;
      if (pct >= 100) uploadState.value = "parsing";
    });
    uploadState.value = "done";
    await loadResumes();
    selectedId.value = created.id;
    setTimeout(() => { if (uploadState.value === "done") uploadState.value = "idle"; }, 2000);
  } catch {
    uploadError.value = "上传或解析失败，请重试";
    uploadState.value = "error";
  }
};
</script>

<style lang="scss" scoped>
.board-head {
  display: flex;
  align-items: flex-start;
  justify-content: space-between;
  gap: 12px;
  h1 { font-size: 22px; font-weight: 700; margin: 0; color: var(--el-text-color-primary); }
  .board-sub { margin: 4px 0 0; font-size: 13px; line-height: 1.7; color: var(--el-text-color-secondary); }
}
.stat-pill {
  display: inline-block;
  padding: 1px 8px;
  margin: 0 2px;
  border-radius: 6px;
  font-size: 12px;
  font-weight: 500;
  background: color-mix(in srgb, var(--el-color-primary) 10%, transparent);
  color: var(--el-color-primary);
  &.warn { background: color-mix(in srgb, var(--el-color-warning) 12%, transparent); color: var(--el-color-warning); }
}
.head-actions { display: flex; gap: 8px; flex-shrink: 0; }

/* ---------- 布局 ---------- */
.resume-layout {
  display: grid;
  grid-template-columns: 300px minmax(0, 1fr);
  gap: 12px;
  flex: 1;
  min-height: 0;
}

/* ---------- 左侧列表 ---------- */
.resume-list {
  display: flex;
  flex-direction: column;
  gap: 6px;
  align-self: start;
  position: sticky;
  top: 0;
  max-height: calc(100vh - 120px);
  overflow-y: auto;
  padding: 12px;
  background: color-mix(in srgb, var(--el-bg-color) 76%, transparent);
  border: 1px solid color-mix(in srgb, var(--el-border-color) 45%, transparent);
  border-radius: 20px;
  box-shadow: 0 1px 2px rgba(16, 24, 40, 0.03), 0 18px 40px -28px rgba(16, 24, 40, 0.22);
  backdrop-filter: saturate(180%) blur(18px);
}
.list-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 4px 4px 8px;
  font-size: 13px;
  font-weight: 600;
  color: var(--el-text-color-secondary);
  em { font-style: normal; font-weight: 400; color: var(--el-text-color-placeholder); }
}
.resume-card {
  display: flex;
  flex-direction: column;
  gap: 5px;
  padding: 11px 12px;
  border: 1px solid transparent;
  border-radius: 10px;
  background: transparent;
  text-align: left;
  cursor: pointer;
  transition: background 0.18s, border-color 0.18s;
  &:hover { background: color-mix(in srgb, var(--el-color-primary) 5%, transparent); }
  &.active { background: color-mix(in srgb, var(--el-color-primary) 8%, transparent); border-color: var(--el-color-primary); }
}
.card-title-row { display: flex; align-items: center; gap: 6px; }
.card-title { font-size: 13px; font-weight: 600; color: var(--el-text-color-primary); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; flex: 1; min-width: 0; }
.card-status-row { display: flex; align-items: center; gap: 5px; }
.card-meta-row {
  display: flex;
  align-items: center;
  gap: 8px;
  font-size: 11.5px;
  color: var(--el-text-color-secondary);
  .card-time { margin-left: auto; }
}
.card-tag {
  display: inline-block;
  padding: 0 6px;
  border-radius: 4px;
  font-size: 11px;
  line-height: 17px;
  font-weight: 500;
  &.default { color: var(--el-color-primary); background: color-mix(in srgb, var(--el-color-primary) 10%, transparent); }
  &.edit { color: var(--el-color-success); background: color-mix(in srgb, var(--el-color-success) 10%, transparent); }
  &.upload { color: var(--el-color-warning); background: color-mix(in srgb, var(--el-color-warning) 10%, transparent); }
  &.approved { color: var(--el-color-success); background: color-mix(in srgb, var(--el-color-success) 10%, transparent); }
  &.pending { color: var(--el-text-color-secondary); background: var(--el-fill-color-light); }
  &.needs_revision { color: var(--el-color-danger); background: color-mix(in srgb, var(--el-color-danger) 10%, transparent); }
}

/* ---------- 上传拖拽区 ---------- */
.upload-zone {
  margin-top: 8px;
  padding: 20px 12px;
  border: 1.5px dashed var(--el-border-color);
  border-radius: 12px;
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 4px;
  cursor: pointer;
  transition: border-color 0.2s, background 0.2s;
  text-align: center;
  &:hover { border-color: var(--el-color-primary); background: color-mix(in srgb, var(--el-color-primary) 3%, transparent); }
  &.dragover { border-color: var(--el-color-primary); background: color-mix(in srgb, var(--el-color-primary) 6%, transparent); }
  &.busy { cursor: default; }
}
.hidden-file-input { display: none; }
.upload-icon {
  font-size: 28px;
  color: var(--el-text-color-secondary);
  margin-bottom: 4px;
  &.spinning { color: var(--el-color-primary); animation: spin 1s linear infinite; }
  &.success { color: var(--el-color-success); }
  &.error { color: var(--el-color-danger); }
}
.upload-main-text { margin: 0; font-size: 13px; font-weight: 600; color: var(--el-text-color-primary); }
.upload-sub-text { margin: 0; font-size: 11.5px; color: var(--el-text-color-secondary); }
.upload-filename { margin: 0 0 6px; font-size: 12px; color: var(--el-text-color-primary); max-width: 100%; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
.upload-status-text { margin: 4px 0 0; font-size: 11.5px; color: var(--el-text-color-secondary); }
@keyframes spin { to { transform: rotate(360deg); } }

/* ---------- 右侧详情 ---------- */
.resume-detail {
  padding: 16px 20px;
  background: color-mix(in srgb, var(--el-bg-color) 76%, transparent);
  border: 1px solid color-mix(in srgb, var(--el-border-color) 45%, transparent);
  border-radius: 20px;
  box-shadow: 0 1px 2px rgba(16, 24, 40, 0.03), 0 18px 40px -28px rgba(16, 24, 40, 0.22);
  backdrop-filter: saturate(180%) blur(18px);
}

.detail-toolbar {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding-bottom: 12px;
  border-bottom: 1px solid var(--el-border-color-lighter);
}
.tab-group {
  display: flex;
  gap: 4px;
  button {
    padding: 5px 16px;
    border: 1px solid var(--el-border-color-light);
    border-radius: 8px;
    background: var(--el-bg-color);
    color: var(--el-text-color-regular);
    font: inherit;
    font-size: 13px;
    cursor: pointer;
    transition: all 0.15s;
    &.active { color: var(--el-color-primary); border-color: var(--el-color-primary); background: color-mix(in srgb, var(--el-color-primary) 6%, transparent); }
  }
}
.del-btn {
  display: inline-flex;
  align-items: center;
  gap: 4px;
  padding: 5px 12px;
  border: 1px solid var(--el-border-color-light);
  border-radius: 8px;
  background: var(--el-bg-color);
  color: var(--el-text-color-secondary);
  font: inherit;
  font-size: 13px;
  cursor: pointer;
  &:hover { color: var(--el-color-danger); border-color: var(--el-color-danger); }
}
.toolbar-actions { display: flex; align-items: center; gap: 8px; }
.tool-btn {
  display: inline-flex;
  align-items: center;
  gap: 4px;
  padding: 5px 12px;
  border: 1px solid var(--el-border-color-light);
  border-radius: 8px;
  background: var(--el-bg-color);
  color: var(--el-text-color-regular);
  font: inherit;
  font-size: 13px;
  cursor: pointer;
  transition: all 0.15s;
  &:hover { color: var(--el-color-primary); border-color: var(--el-color-primary); }
  &.primary { color: #fff; background: var(--el-color-primary); border-color: var(--el-color-primary); &:hover { opacity: 0.88; } }
}

/* 审核横幅 */
.review-banner {
  display: flex;
  align-items: center;
  gap: 8px;
  padding: 10px 14px;
  margin: 12px 0;
  border-radius: 10px;
  font-size: 13px;
  line-height: 1.5;
  &.approved { background: color-mix(in srgb, var(--el-color-primary) 8%, transparent); color: var(--el-color-primary); }
  &.revision { background: color-mix(in srgb, var(--el-color-danger) 8%, transparent); color: var(--el-color-danger); }
  &.pending { background: color-mix(in srgb, var(--el-color-warning) 8%, transparent); color: var(--el-color-warning); }
}

/* 表单区块 */
.ai-panel {
  margin: 12px 0;
  padding: 14px 16px;
  border: 1px solid color-mix(in srgb, #8b5cf6 22%, transparent);
  border-radius: 12px;
  background: color-mix(in srgb, #8b5cf6 5%, transparent);
}
.ai-head { display: flex; align-items: center; gap: 10px; flex-wrap: wrap; }
.ai-title { font-size: 14px; font-weight: 700; color: #7c3aed; }
.ai-score {
  padding: 1px 10px;
  border-radius: 999px;
  font-size: 13px;
  font-weight: 700;
  color: #fff;
  &.good { background: var(--el-color-success); }
  &.mid { background: var(--el-color-warning); }
  &.low { background: var(--el-color-danger); }
}
.ai-time { font-size: 12px; color: var(--el-text-color-secondary); }
.ai-actions { margin-left: auto; display: flex; gap: 8px; }
.ai-warn { margin: 8px 0 0; font-size: 12.5px; line-height: 1.6; color: var(--el-color-danger); }
.inline-link {
  padding: 0 2px;
  border: none;
  background: none;
  font: inherit;
  color: var(--el-color-primary);
  text-decoration: underline;
  cursor: pointer;
}
.inline-link:hover { opacity: 0.8; }
.ai-note {
  margin: 8px 0 0;
  padding: 6px 10px;
  border-radius: 6px;
  font-size: 12.5px;
  line-height: 1.6;
  color: var(--el-color-success);
  background: color-mix(in srgb, var(--el-color-success) 10%, transparent);
}
.ai-summary { margin: 8px 0 0; font-size: 13px; line-height: 1.7; color: var(--el-text-color-regular); }
.ai-suggestions { margin: 10px 0 0; padding: 0; list-style: none; display: flex; flex-direction: column; gap: 6px; }
.ai-item {
  display: flex;
  align-items: baseline;
  gap: 8px;
  font-size: 12.5px;
  line-height: 1.6;
  .sev-tag { flex-shrink: 0; padding: 0 8px; border-radius: 4px; font-size: 11px; line-height: 18px; font-weight: 600; }
  &.high .sev-tag { color: var(--el-color-danger); background: color-mix(in srgb, var(--el-color-danger) 10%, transparent); }
  &.medium .sev-tag { color: var(--el-color-warning); background: color-mix(in srgb, var(--el-color-warning) 12%, transparent); }
  &.low .sev-tag { color: var(--el-color-success); background: color-mix(in srgb, var(--el-color-success) 10%, transparent); }
  .sev-title { font-weight: 600; color: var(--el-text-color-primary); flex-shrink: 0; }
  .sev-detail { color: var(--el-text-color-secondary); }
}

.form-block {
  padding: 14px 0;
  border-bottom: 1px solid var(--el-border-color-lighter);
  &:last-child { border-bottom: 0; }
}
.form-label { display: block; font-size: 14px; font-weight: 600; color: var(--el-text-color-primary); margin-bottom: 8px; }
.form-hint { margin: 0 0 8px; font-size: 12px; color: var(--el-text-color-secondary); line-height: 1.5; }
.block-head-row { display: flex; align-items: center; justify-content: space-between; }
.link-btn {
  border: 0;
  background: transparent;
  color: var(--el-color-primary);
  font: inherit;
  font-size: 12px;
  cursor: pointer;
  &:hover { text-decoration: underline; }
}

.title-input-wrap { position: relative; display: flex; align-items: center; }
.title-input {
  width: 100%;
  padding: 8px 60px 8px 12px;
  border: 1px solid var(--el-border-color);
  border-radius: 10px;
  font: inherit;
  font-size: 14px;
  outline: none;
  transition: border-color 0.15s;
  &:focus { border-color: var(--el-color-primary); }
}
.char-count { position: absolute; right: 12px; font-size: 12px; color: var(--el-text-color-placeholder); pointer-events: none; }

.basic-grid {
  display: grid;
  grid-template-columns: repeat(2, 1fr);
  gap: 10px 16px;
}
.basic-field { display: flex; flex-direction: column; gap: 4px; }
.basic-label { font-size: 12px; color: var(--el-text-color-secondary); }
.basic-input {
  padding: 7px 12px;
  border: 1px solid var(--el-border-color);
  border-radius: 8px;
  font: inherit;
  font-size: 13px;
  outline: none;
  transition: border-color 0.15s;
  &:focus { border-color: var(--el-color-primary); }
}

/* 内容顺序 */
.order-list { display: flex; flex-direction: column; gap: 6px; }
.order-item {
  display: flex;
  align-items: center;
  gap: 8px;
  padding: 8px 12px;
  border-radius: 8px;
  background: var(--el-fill-color-light);
  border: 1px dashed transparent;
  .order-idx { width: 22px; height: 22px; display: flex; align-items: center; justify-content: center; border-radius: 50%; background: var(--el-color-primary); color: #fff; font-size: 12px; flex-shrink: 0; }
  .order-name { flex: 1; font-size: 13px; color: var(--el-text-color-primary); }
  .order-btns { display: flex; gap: 4px; }
  .order-grip { color: var(--el-text-color-placeholder); cursor: grab; flex-shrink: 0; }
  &:not(.fixed) { cursor: grab; }
  &.fixed .order-grip { visibility: hidden; }
  &.dragging { opacity: 0.45; }
  &.drag-over { border-color: var(--el-color-primary); background: color-mix(in srgb, var(--el-color-primary) 8%, var(--el-fill-color-light)); }
}
.order-btn {
  padding: 3px 10px;
  border: 1px solid var(--el-border-color-light);
  border-radius: 6px;
  background: var(--el-bg-color);
  color: var(--el-text-color-secondary);
  font: inherit;
  font-size: 12px;
  cursor: pointer;
  transition: all 0.15s;
  &:hover:not(:disabled) { color: var(--el-color-primary); border-color: var(--el-color-primary); }
  &:disabled { opacity: 0.4; cursor: default; }
}

/* 分区编辑器：条目网格 + 删除按钮 */
.block-order-btns { display: flex; align-items: center; gap: 6px; }
.entry-editor {
  position: relative;
  padding: 12px;
  margin-bottom: 10px;
  border: 1px solid var(--el-border-color-light);
  border-radius: 10px;
  background: var(--el-fill-color-extra-light);
}
.entry-grid { display: grid; grid-template-columns: repeat(2, 1fr); gap: 10px 16px; }
.entry-textarea {
  width: 100%;
  margin-top: 10px;
  padding: 8px 12px;
  border: 1px solid var(--el-border-color);
  border-radius: 8px;
  background: var(--el-bg-color);
  color: var(--el-text-color-primary);
  font: inherit;
  font-size: 13px;
  line-height: 1.6;
  resize: vertical;
  outline: none;
  transition: border-color 0.15s;
  &:focus { border-color: var(--el-color-primary); }
}
.entry-del {
  position: absolute;
  top: 10px;
  right: 10px;
  padding: 2px 8px;
  border: 0;
  border-radius: 6px;
  background: transparent;
  color: var(--el-text-color-placeholder);
  font-size: 12px;
  cursor: pointer;
  transition: all 0.15s;
  &:hover { color: var(--el-color-danger); background: color-mix(in srgb, var(--el-color-danger) 10%, transparent); }
}
.skill-editor {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 8px;
}
.skill-chip {
  display: inline-flex;
  align-items: center;
  gap: 4px;
  padding: 4px 10px;
  border-radius: 999px;
  background: color-mix(in srgb, var(--el-color-primary) 10%, transparent);
  color: var(--el-color-primary);
  font-size: 12.5px;
  .skill-x {
    border: 0;
    background: transparent;
    color: inherit;
    font-size: 13px;
    line-height: 1;
    cursor: pointer;
    opacity: 0.6;
    &:hover { opacity: 1; }
  }
}
.skill-input { width: 180px; }

/* ---------- 预览模式：PDF 纸张文档 ---------- */
.paper-sheet {
  max-width: 720px;
  margin: 20px auto;
  padding: 48px 56px;
  background: #fff;
  border-radius: 4px;
  box-shadow: 0 2px 16px rgba(0, 0, 0, 0.08);
}
.paper-header {
  padding-bottom: 18px;
  border-bottom: 2px solid var(--el-text-color-primary);
  margin-bottom: 22px;
}
.paper-name { margin: 0; font-size: 26px; font-weight: 700; color: var(--el-text-color-primary); letter-spacing: 1px; }
.paper-intent { margin: 6px 0 0; font-size: 14px; color: var(--el-text-color-secondary); }
.paper-contact { margin-top: 8px; font-size: 13px; color: var(--el-text-color-secondary); display: flex; gap: 4px; }
.paper-section { margin-bottom: 20px; }
.paper-section-title {
  margin: 0 0 12px;
  font-size: 16px;
  font-weight: 700;
  color: var(--el-text-color-primary);
  padding-bottom: 6px;
  border-bottom: 1px solid var(--el-border-color-light);
}
.paper-entry { margin-bottom: 14px; }
.paper-entry-head { display: flex; align-items: baseline; justify-content: space-between; gap: 12px; }
.paper-entry-title { font-size: 14px; font-weight: 600; color: var(--el-text-color-primary); }
.paper-entry-time { font-size: 12px; color: var(--el-text-color-secondary); flex-shrink: 0; }
.paper-entry-role { margin: 3px 0 0; font-size: 13px; font-weight: 500; color: var(--el-text-color-regular); }
.paper-entry-detail { margin: 4px 0 0; font-size: 13px; line-height: 1.7; color: var(--el-text-color-regular); white-space: pre-wrap; }
.paper-stack { margin-top: 6px; font-size: 12px; color: var(--el-text-color-secondary); }
.paper-stack-label { font-weight: 600; }
.paper-skills { display: flex; flex-wrap: wrap; gap: 8px; }
.paper-skill-chip {
  padding: 4px 12px;
  border-radius: 6px;
  font-size: 12px;
  background: var(--el-fill-color-light);
  color: var(--el-text-color-regular);
}

/* ---------- 打印 / 导出 PDF ---------- */
@media print {
  .resume-page > *:not(.resume-layout) { display: none !important; }
  .resume-list { display: none !important; }
  .detail-toolbar { display: none !important; }
  .review-banner { display: none !important; }
  .ai-panel { display: none !important; }
  .upload-zone { display: none !important; }
  .resume-detail { border: 0; padding: 0; background: #fff; }
  .paper-sheet {
    margin: 0;
    padding: 0;
    box-shadow: none;
    max-width: none;
    border-radius: 0;
  }
  @page { margin: 1.5cm; }
}

@media (max-width: 900px) {
  .resume-layout { grid-template-columns: 1fr; }
  .basic-grid { grid-template-columns: 1fr; }
}

/* AI 建议按钮：有报告时以主题色强调 */
.tool-btn.ai-btn {
  color: var(--el-color-primary);
  border-color: color-mix(in srgb, var(--el-color-primary) 32%, transparent);
  background: color-mix(in srgb, var(--el-color-primary) 6%, transparent);
  &.has-report { font-weight: 600; }
  &:disabled { color: var(--el-text-color-placeholder); border-color: var(--el-border-color); background: transparent; }
}
.ai-panel-foot {
  display: flex; align-items: center; justify-content: space-between; gap: 12px;
  margin-top: 10px; font-size: 12px; color: var(--el-text-color-secondary);
  .ai-count i { font-style: normal; color: var(--el-color-warning); }
}

/* AI 建议按钮：有报告时以主题色强调 */
.tool-btn.ai-btn {
  color: var(--el-color-primary);
  border-color: color-mix(in srgb, var(--el-color-primary) 32%, transparent);
  background: color-mix(in srgb, var(--el-color-primary) 6%, transparent);
  &.has-report { font-weight: 600; }
  &:disabled { color: var(--el-text-color-placeholder); border-color: var(--el-border-color); background: transparent; }
}
.ai-panel-foot {
  display: flex; align-items: center; justify-content: space-between; gap: 12px;
  margin-top: 10px; font-size: 12px; color: var(--el-text-color-secondary);
  .ai-count i { font-style: normal; color: var(--el-color-warning); }
}
</style>
<style lang="scss">
/* AI 诊断报告弹窗（dialog 挂到 body，故用全局样式并以类名限定） */
.ai-report-dialog {
  border-radius: 20px;
  max-width: 92vw;

  .rd-head { display: flex; align-items: baseline; gap: 10px; }
  .rd-title { font-size: 16px; font-weight: 700; color: var(--el-text-color-primary); letter-spacing: -0.01em; }
  .rd-time { font-size: 11.5px; color: var(--el-text-color-placeholder); }

  .rd-body {
    max-height: 68vh; overflow-y: auto; padding-right: 6px;
    &::-webkit-scrollbar { width: 6px; }
    &::-webkit-scrollbar-thumb { background: var(--el-border-color); border-radius: 999px; }
  }

  .rd-top { display: grid; grid-template-columns: 128px minmax(0, 1fr); gap: 20px; align-items: center; }

  .rd-score {
    display: flex; flex-direction: column; align-items: center; justify-content: center;
    padding: 16px 8px; border-radius: 18px;
    background: color-mix(in srgb, var(--el-fill-color-light) 70%, transparent);
    border: 1px solid var(--el-border-color-lighter);
    .rd-num { font-size: 40px; font-weight: 800; line-height: 1; font-variant-numeric: tabular-nums; }
    .rd-unit { margin-top: 2px; font-size: 12px; color: var(--el-text-color-secondary); }
    .rd-label { margin-top: 6px; font-size: 11.5px; color: var(--el-text-color-secondary); }
    &.good .rd-num { color: var(--el-color-success); }
    &.mid .rd-num { color: var(--el-color-warning); }
    &.low .rd-num { color: var(--el-color-danger); }
  }

  .rd-summary p { margin: 0 0 12px; font-size: 13.5px; line-height: 1.75; color: var(--el-text-color-primary); }
  .rd-dims { display: flex; flex-direction: column; gap: 8px; }
  .rd-dim { display: grid; grid-template-columns: 78px minmax(0, 1fr) 30px; align-items: center; gap: 10px; }
  .rd-dim-name { font-size: 12px; color: var(--el-text-color-secondary); }
  .rd-dim-bar {
    height: 7px; border-radius: 999px; background: var(--el-fill-color); overflow: hidden;
    i { display: block; height: 100%; border-radius: 999px; }
    i.good { background: var(--el-color-success); }
    i.mid { background: var(--el-color-warning); }
    i.low { background: var(--el-color-danger); }
  }
  .rd-dim-val { font-size: 12px; font-weight: 600; text-align: right; color: var(--el-text-color-primary); font-variant-numeric: tabular-nums; }
  .rd-dim-empty { margin: 0; font-size: 12px; color: var(--el-text-color-placeholder); }

  .rd-block { margin-top: 20px; }
  .rd-block h4 {
    margin: 0 0 10px; font-size: 13px; font-weight: 600; color: var(--el-text-color-primary);
    .rd-sub { margin-left: 8px; font-size: 11.5px; font-weight: 400; color: var(--el-text-color-placeholder); }
  }

  .rd-highlights {
    margin: 0; padding: 12px 14px 12px 30px; border-radius: 12px;
    background: color-mix(in srgb, var(--el-color-success) 7%, transparent);
    li { font-size: 12.5px; line-height: 1.75; color: var(--el-text-color-regular); }
  }

  .rd-suggests { margin: 0; padding: 0; list-style: none; display: flex; flex-direction: column; gap: 10px; }
  .rd-suggests li {
    display: flex; gap: 10px; padding: 12px 14px; border-radius: 12px;
    background: var(--el-fill-color-light);
    border-left: 3px solid var(--el-border-color);
    &.high { border-left-color: var(--el-color-danger); }
    &.medium { border-left-color: var(--el-color-warning); }
    &.low { border-left-color: var(--el-color-success); }
  }
  .rd-sev {
    flex-shrink: 0; height: 20px; padding: 0 8px; border-radius: 6px;
    display: inline-flex; align-items: center;
    font-size: 11px; font-weight: 600;
    background: var(--el-bg-color); color: var(--el-text-color-secondary);
    .rd-suggests li.high & { color: var(--el-color-danger); }
    .rd-suggests li.medium & { color: var(--el-color-warning); }
    .rd-suggests li.low & { color: var(--el-color-success); }
  }
  .rd-sg-body {
    min-width: 0;
    strong { display: block; font-size: 13px; color: var(--el-text-color-primary); }
    p { margin: 4px 0 0; font-size: 12px; line-height: 1.75; color: var(--el-text-color-secondary); }
  }

  .rd-keywords { display: flex; flex-wrap: wrap; gap: 8px; span {
    padding: 4px 10px; border-radius: 999px; font-size: 11.5px;
    color: var(--el-color-primary);
    background: color-mix(in srgb, var(--el-color-primary) 9%, transparent);
  } }

  .rd-foot { display: flex; align-items: center; justify-content: space-between; gap: 12px; }
  .rd-foot-tip { font-size: 11.5px; color: var(--el-text-color-placeholder); }

  @media (max-width: 720px) {
    .rd-top { grid-template-columns: 1fr; }
    .rd-score { flex-direction: row; gap: 8px; padding: 10px; }
  }
}
</style>

<style lang="scss">
/* AI 诊断报告弹窗（dialog 挂到 body，故用全局样式并以类名限定） */
.ai-report-dialog {
  border-radius: 20px;
  max-width: 92vw;

  .rd-head { display: flex; align-items: baseline; gap: 10px; }
  .rd-title { font-size: 16px; font-weight: 700; color: var(--el-text-color-primary); letter-spacing: -0.01em; }
  .rd-time { font-size: 11.5px; color: var(--el-text-color-placeholder); }

  .rd-body {
    max-height: 68vh; overflow-y: auto; padding-right: 6px;
    &::-webkit-scrollbar { width: 6px; }
    &::-webkit-scrollbar-thumb { background: var(--el-border-color); border-radius: 999px; }
  }

  .rd-top { display: grid; grid-template-columns: 128px minmax(0, 1fr); gap: 20px; align-items: center; }

  .rd-score {
    display: flex; flex-direction: column; align-items: center; justify-content: center;
    padding: 16px 8px; border-radius: 18px;
    background: color-mix(in srgb, var(--el-fill-color-light) 70%, transparent);
    border: 1px solid var(--el-border-color-lighter);
    .rd-num { font-size: 40px; font-weight: 800; line-height: 1; font-variant-numeric: tabular-nums; }
    .rd-unit { margin-top: 2px; font-size: 12px; color: var(--el-text-color-secondary); }
    .rd-label { margin-top: 6px; font-size: 11.5px; color: var(--el-text-color-secondary); }
    &.good .rd-num { color: var(--el-color-success); }
    &.mid .rd-num { color: var(--el-color-warning); }
    &.low .rd-num { color: var(--el-color-danger); }
  }

  .rd-summary p { margin: 0 0 12px; font-size: 13.5px; line-height: 1.75; color: var(--el-text-color-primary); }
  .rd-dims { display: flex; flex-direction: column; gap: 8px; }
  .rd-dim { display: grid; grid-template-columns: 78px minmax(0, 1fr) 30px; align-items: center; gap: 10px; }
  .rd-dim-name { font-size: 12px; color: var(--el-text-color-secondary); }
  .rd-dim-bar {
    height: 7px; border-radius: 999px; background: var(--el-fill-color); overflow: hidden;
    i { display: block; height: 100%; border-radius: 999px; }
    i.good { background: var(--el-color-success); }
    i.mid { background: var(--el-color-warning); }
    i.low { background: var(--el-color-danger); }
  }
  .rd-dim-val { font-size: 12px; font-weight: 600; text-align: right; color: var(--el-text-color-primary); font-variant-numeric: tabular-nums; }
  .rd-dim-empty { margin: 0; font-size: 12px; color: var(--el-text-color-placeholder); }

  .rd-block { margin-top: 20px; }
  .rd-block h4 {
    margin: 0 0 10px; font-size: 13px; font-weight: 600; color: var(--el-text-color-primary);
    .rd-sub { margin-left: 8px; font-size: 11.5px; font-weight: 400; color: var(--el-text-color-placeholder); }
  }

  .rd-highlights {
    margin: 0; padding: 12px 14px 12px 30px; border-radius: 12px;
    background: color-mix(in srgb, var(--el-color-success) 7%, transparent);
    li { font-size: 12.5px; line-height: 1.75; color: var(--el-text-color-regular); }
  }

  .rd-suggests { margin: 0; padding: 0; list-style: none; display: flex; flex-direction: column; gap: 10px; }
  .rd-suggests li {
    display: flex; gap: 10px; padding: 12px 14px; border-radius: 12px;
    background: var(--el-fill-color-light);
    border-left: 3px solid var(--el-border-color);
    &.high { border-left-color: var(--el-color-danger); }
    &.medium { border-left-color: var(--el-color-warning); }
    &.low { border-left-color: var(--el-color-success); }
  }
  .rd-sev {
    flex-shrink: 0; height: 20px; padding: 0 8px; border-radius: 6px;
    display: inline-flex; align-items: center;
    font-size: 11px; font-weight: 600;
    background: var(--el-bg-color); color: var(--el-text-color-secondary);
    .rd-suggests li.high & { color: var(--el-color-danger); }
    .rd-suggests li.medium & { color: var(--el-color-warning); }
    .rd-suggests li.low & { color: var(--el-color-success); }
  }
  .rd-sg-body {
    min-width: 0;
    strong { display: block; font-size: 13px; color: var(--el-text-color-primary); }
    p { margin: 4px 0 0; font-size: 12px; line-height: 1.75; color: var(--el-text-color-secondary); }
  }

  .rd-keywords { display: flex; flex-wrap: wrap; gap: 8px; span {
    padding: 4px 10px; border-radius: 999px; font-size: 11.5px;
    color: var(--el-color-primary);
    background: color-mix(in srgb, var(--el-color-primary) 9%, transparent);
  } }

  .rd-foot { display: flex; align-items: center; justify-content: space-between; gap: 12px; }
  .rd-foot-tip { font-size: 11.5px; color: var(--el-text-color-placeholder); }

  @media (max-width: 720px) {
    .rd-top { grid-template-columns: 1fr; }
    .rd-score { flex-direction: row; gap: 8px; padding: 10px; }
  }
}
</style>
