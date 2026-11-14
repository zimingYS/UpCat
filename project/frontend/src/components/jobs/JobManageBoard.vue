<template>
  <div class="admin-shell">
    <AdminHero :title="heading.title" :subtitle="heading.subtitle">
      <template #actions>
        <el-radio-group
          v-if="isTeacher"
          :model-value="viewMode"
          size="small"
          @update:model-value="onViewModeChange"
        >
          <el-radio-button value="all">全部职位</el-radio-button>
          <el-radio-button value="mine">我发布的</el-radio-button>
        </el-radio-group>
        <!-- 端内闭环：教师端不提供跳往学生端的入口，避免两个布局互相串流 -->
        <el-button v-if="!isTeacher" @click="goTags">
          <el-icon><PriceTag /></el-icon>管理职位分类
        </el-button>
        <el-button type="primary" :icon="Plus" @click="openCreate">新建职位</el-button>
      </template>

      <template #stats>
        <AdminStat v-for="s in statCards" :key="s.key" :value="s.value" :label="s.label" />
      </template>

      <template #toolbar>
        <div class="admin-hero__toolbar-left hero-tabs">
          <div class="admin-tabs">
            <button
              v-for="tab in statusTabs"
              :key="tab.key"
              type="button"
              class="admin-tab"
              :class="{ 'is-active': activeStatus === tab.key }"
              @click="setStatus(tab.key)"
            >
              {{ tab.label }}
            </button>
          </div>
          <span class="tb-divider" />
          <div class="admin-tabs">
            <button
              v-for="tag in tagTabs"
              :key="tag.slug"
              type="button"
              class="admin-tab"
              :class="{ 'is-active': activeTag === tag.slug }"
              @click="setTag(tag.slug)"
            >
              <span v-if="tag.color" class="dot" :style="{ background: tag.color }" />{{ tag.name }}
            </button>
          </div>
        </div>
        <div class="admin-hero__toolbar-right">
          <el-input
            v-model="keyword"
            class="admin-field"
            style="width: 210px"
            placeholder="搜索职位 / 公司"
            :prefix-icon="Search"
            clearable
            @input="onKeywordInput"
          />
          <span class="total-tip">共 {{ total }} 条</span>
        </div>
      </template>
    </AdminHero>

    <div class="admin-surface table-card">
      <el-table :data="items" v-loading="loading" stripe height="100%" class="jb-table" style="width: 100%">
        <el-table-column label="职位" min-width="220">
          <template #default="{ row }">
            <div class="job-cell">
              <div class="job-cell-with-logo">
                <CompanyAvatar :company="row.company" :logo="row.company_logo" :size="34" :radius="8" />
                <div class="job-cell-text">
                  <span class="job-title">{{ row.title }}</span>
                  <span class="job-company">{{ row.company }}</span>
                </div>
              </div>
            </div>
          </template>
        </el-table-column>
        <el-table-column label="职位分类" min-width="160">
          <template #default="{ row }">
            <div class="tag-list">
              <span
                v-for="tag in row.tags"
                :key="tag.id"
                class="tag-chip"
                :style="{ color: tag.color, borderColor: tag.color }"
              >{{ tag.name }}</span>
              <span v-if="!row.tags.length" class="muted">未分类</span>
            </div>
          </template>
        </el-table-column>
        <el-table-column label="薪资" width="110">
          <template #default="{ row }">{{ row.salary_text }}</template>
        </el-table-column>
        <el-table-column label="学历" width="90">
          <template #default="{ row }">{{ row.degree_required || "不限" }}</template>
        </el-table-column>
        <el-table-column label="类型 / 地点" min-width="140">
          <template #default="{ row }">
            <div class="muted-sm">{{ row.employment_type || "—" }}</div>
            <div class="muted-sm">{{ row.location || "—" }}</div>
          </template>
        </el-table-column>
        <el-table-column label="发布人" width="110">
          <template #default="{ row }">
            <el-tag v-if="isOwner(row)" size="small" type="primary" effect="plain">我</el-tag>
            <span v-else class="muted-sm">{{ row.publisher_name || "其他发布人" }}</span>
          </template>
        </el-table-column>
        <el-table-column label="状态" width="100">
          <template #default="{ row }">
            <el-tag size="small" :type="statusType(row.status)" effect="plain">
              {{ statusLabel(row.status) }}
            </el-tag>
          </template>
        </el-table-column>
        <el-table-column label="截止 / 更新" min-width="130">
          <template #default="{ row }">
            <div class="muted-sm">截止 {{ row.deadline || "不限" }}</div>
            <div class="muted-sm">{{ formatDate(row.created_at) }} 创建</div>
          </template>
        </el-table-column>
        <el-table-column label="操作" width="290" fixed="right">
          <template #default="{ row }">
            <template v-if="canManage(row)">
              <el-button size="small" link type="primary" @click="viewJob(row)">查看</el-button>
              <el-button v-if="isTeacher" size="small" link type="primary" @click="goApplicants(row)">投递</el-button>
              <el-button size="small" link type="primary" @click="openEdit(row)">编辑</el-button>
              <el-button
                v-if="row.status !== 'published'"
                size="small"
                link
                type="success"
                @click="handlePublish(row)"
              >上架</el-button>
              <el-button
                v-else
                size="small"
                link
                type="warning"
                @click="handleClose(row)"
              >下架</el-button>
              <el-popconfirm
                title="删除后该职位与学生投递记录将一并移除，确认？"
                width="280"
                @confirm="handleDelete(row)"
              >
                <template #reference>
                  <el-button size="small" link type="danger">删除</el-button>
                </template>
              </el-popconfirm>
            </template>
            <template v-else>
              <el-button size="small" link type="primary" @click="viewJob(row)">查看</el-button>
              <span class="muted-sm">非本人发布</span>
            </template>
          </template>
        </el-table-column>
        <template #empty>
          <el-empty :description="emptyText">
            <el-button v-if="isTeacher && mineOnly" size="small" @click="onViewModeChange('all')">
              浏览全部职位
            </el-button>
            <el-button type="primary" size="small" @click="openCreate">新建职位</el-button>
          </el-empty>
        </template>
      </el-table>

      <div class="pager">
        <el-pagination
          background
          layout="prev, pager, next"
          :total="total"
          :page-size="pageSize"
          :current-page="page"
          @current-change="onPageChange"
        />
      </div>
    </div>

    <!-- 新建 / 编辑抽屉 -->
    <el-drawer
      v-model="drawerVisible"
      :title="editingId ? '编辑职位' : '新建职位'"
      direction="rtl"
      size="620px"
      destroy-on-close
      class="job-drawer"
    >
      <el-form :model="form" label-width="96px" label-position="right">
        <el-form-item label="职位名称" required>
          <el-input v-model="form.title" maxlength="80" show-word-limit placeholder="如：Java 后端开发工程师" />
        </el-form-item>
        <el-form-item label="公司" required>
          <el-input v-model="form.company" maxlength="60" placeholder="如：字节跳动" />
        </el-form-item>
        <el-form-item label="公司头像">
          <div class="logo-field">
            <CompanyAvatar :company="form.company" :logo="form.company_logo || null" :size="56" :radius="14" />
            <div class="logo-field-main">
              <div class="logo-field-actions">
                <el-upload
                  :show-file-list="false"
                  accept="image/png,image/jpeg,image/webp"
                  :before-upload="onLogoPick"
                >
                  <el-button size="small" :loading="logoUploading">上传图片</el-button>
                </el-upload>
                <el-button v-if="form.company_logo" size="small" link type="danger" @click="form.company_logo = ''">
                  恢复默认
                </el-button>
              </div>
              <p class="form-hint">png / jpg / webp，≤ 2MB。头像按公司名共享，该公司下所有职位会同步显示。</p>
            </div>
          </div>
        </el-form-item>
        <el-form-item label="职位分类">
          <el-select v-model="form.tag_ids" multiple collapse-tags collapse-tags-tooltip placeholder="可多选（来自标签管理）" style="width: 100%">
            <el-option v-for="tag in tagOptions" :key="tag.id" :label="tag.name" :value="tag.id">
              <span class="dot" :style="{ background: tag.color }" />{{ tag.name }}
            </el-option>
          </el-select>
          <div class="form-hint">
            <template v-if="isTeacher">职位分类由管理员在「标签管理」统一维护，这里只能选择已有分类。</template>
            <template v-else>
              没有合适的分类？到
              <el-link type="primary" :underline="false" @click="goTags">标签管理</el-link>
              里新增「职位分类」。
            </template>
          </div>
        </el-form-item>
        <el-form-item label="招聘类型">
          <el-select v-model="form.employment_type" clearable placeholder="校招 / 日常实习 / 社招" style="width: 100%">
            <el-option label="校招" value="校招" />
            <el-option label="日常实习" value="日常实习" />
            <el-option label="暑期实习" value="暑期实习" />
            <el-option label="社招" value="社招" />
          </el-select>
        </el-form-item>
        <el-form-item label="工作地点">
          <el-input v-model="form.location" maxlength="40" placeholder="如：武汉" />
        </el-form-item>
        <el-form-item label="薪资范围">
          <div class="flex flex-items-center gap-8px">
            <el-input-number v-model="form.salary_min" :min="0" :max="1000" controls-position="right" style="width: 130px" placeholder="最低" />
            <span class="muted">—</span>
            <el-input-number v-model="form.salary_max" :min="0" :max="1000" controls-position="right" style="width: 130px" placeholder="最高" />
            <span class="muted">K / 月</span>
          </div>
        </el-form-item>
        <el-form-item label="学历要求">
          <el-select v-model="form.degree_required" clearable placeholder="不限" style="width: 160px">
            <el-option label="不限" value="不限" />
            <el-option label="大专" value="大专" />
            <el-option label="本科" value="本科" />
            <el-option label="硕士" value="硕士" />
            <el-option label="博士" value="博士" />
          </el-select>
        </el-form-item>
        <el-form-item label="技能要求">
          <el-select
            v-model="form.skills"
            multiple
            filterable
            allow-create
            default-first-option
            :reserve-keyword="false"
            placeholder="输入后回车添加，如 Python"
            style="width: 100%"
          />
        </el-form-item>
        <el-form-item label="截止日期">
          <el-date-picker v-model="form.deadline" type="date" value-format="YYYY-MM-DD" placeholder="不填表示长期有效" style="width: 180px" />
        </el-form-item>
        <el-form-item label="职位描述">
          <el-input v-model="form.description" type="textarea" :rows="6" maxlength="5000" show-word-limit placeholder="工作内容、任职要求、团队介绍…" />
        </el-form-item>
      </el-form>
      <template #footer>
        <div class="drawer-footer">
          <el-button @click="drawerVisible = false">取消</el-button>
          <el-button v-if="!editingId" :loading="saving" @click="handleSubmit('draft')">存为草稿</el-button>
          <el-button type="primary" :loading="saving" @click="handleSubmit(editingId ? 'keep' : 'published')">
            {{ editingId ? "保存修改" : "保存并上架" }}
          </el-button>
        </div>
      </template>
    </el-drawer>
  </div>
</template>

<script setup lang="ts">
import { computed, onMounted, ref } from "vue";
import { useRouter } from "vue-router";
import { Plus, PriceTag, Search } from "@element-plus/icons-vue";
import AdminHero from "@/components/admin/AdminHero.vue";
import AdminStat from "@/components/admin/AdminStat.vue";
import { ElMessage } from "element-plus";
import { jobApi, type Job, type JobPayload, type JobScope, type JobStats, type JobStatus } from "@/api/job.ts";
import CompanyAvatar from "@/components/jobs/CompanyAvatar.vue";
import { tagApi, type Tag } from "@/api/tag.ts";
import useUserStore from "@/stores/modules/user.ts";

const props = withDefaults(defineProps<{ scope?: JobScope }>(), { scope: "admin" });

const router = useRouter();
const userStore = useUserStore();
const isTeacher = computed(() => props.scope === "teacher");

/** 教师范围：all = 本人全部 + 全站已发布（他人只读）；mine = 只看本人 */
const viewMode = ref<"all" | "mine">("all");
const mineOnly = computed(() => isTeacher.value && viewMode.value === "mine");

const heading = computed(() =>
  isTeacher.value
    ? {
        title: "招聘信息",
        subtitle: "管理自己发布的职位；其他老师与管理员发布的职位只读。上架后学生端职位广场立即可见，职位分类与管理员共用同一份标签字典"
      }
    : {
        title: "招聘信息管理",
        subtitle: "发布职位时绑定「标签管理 → 职位分类」，学生端职位广场的筛选栏直接读同一份标签字典"
      }
);

const items = ref<Job[]>([]);
const loading = ref(false);
const saving = ref(false);
const total = ref(0);
const page = ref(1);
const pageSize = 10;

const keyword = ref("");
const activeStatus = ref<JobStatus | "">("");
const activeTag = ref("all");

const stats = ref<JobStats>({ total: 0, published: 0, draft: 0, closed: 0, expired: 0, total_applications: 0, total_views: 0 });
const tagOptions = ref<Tag[]>([]);

const statusTabs: { key: JobStatus | ""; label: string }[] = [
  { key: "", label: "全部" },
  { key: "published", label: "招聘中" },
  { key: "draft", label: "草稿" },
  { key: "closed", label: "已下架" }
];

const statCards = computed(() => [
  {
    key: "" as const,
    label: isTeacher.value ? (mineOnly.value ? "我发布的" : "全站可见") : "全部职位",
    value: stats.value.total
  },
  { key: "published" as const, label: "招聘中", value: stats.value.published },
  { key: "draft" as const, label: "草稿", value: stats.value.draft },
  { key: "closed" as const, label: "已下架", value: stats.value.closed }
]);

const emptyText = computed(() => {
  if (mineOnly.value) return "你还没有发布过职位，点下方「新建职位」开始";
  return isTeacher.value ? "暂无可见职位" : "暂无职位";
});

/** 是否是本人发布的职位（管理员 / 教师都据此判断能否操作） */
const isOwner = (row: Job) => !!userStore.userId && row.publisher_id === userStore.userId;

/** 教师只能操作自己发布的职位；管理员不受发布人限制 */
const canManage = (row: Job) => !isTeacher.value || isOwner(row);

const onViewModeChange = (mode: string | number | boolean | undefined) => {
  viewMode.value = mode === "mine" ? "mine" : "all";
  page.value = 1;
  void fetchList();
  void fetchStats();
};

/** 详情走本端路由（/admin/jobs/:id 或 /teacher/jobs/:id），返回键不会落到学生端 */
const viewJob = (row: Job) => {
  const prefix = props.scope === "teacher" ? "/teacher" : "/admin";
  return router.push(`${prefix}/jobs/${row.id}`);
};

const tagTabs = computed(() => [
  { id: "all", name: "全部分类", slug: "all", color: "" },
  ...tagOptions.value.map((t) => ({ id: t.id, name: t.name, slug: t.slug, color: t.color }))
]);

const statusLabel = (status: string) =>
  status === "published" ? "招聘中" : status === "draft" ? "草稿" : "已下架";
const statusType = (status: string) =>
  status === "published" ? "success" : status === "draft" ? "warning" : "info";

const formatDate = (iso: string) => (iso ? iso.slice(0, 10) : "—");

const fetchList = async () => {
  loading.value = true;
  try {
    const res = await jobApi.managedList(props.scope, {
      keyword: keyword.value || undefined,
      status: activeStatus.value || undefined,
      tag: activeTag.value === "all" ? undefined : activeTag.value,
      mine: mineOnly.value || undefined,
      page: page.value,
      page_size: pageSize
    });
    items.value = res.items;
    total.value = res.total;
  } catch (e) {
    console.error("职位列表加载失败", e);
  } finally {
    loading.value = false;
  }
};

const fetchStats = async () => {
  try {
    stats.value = await jobApi.managedStats(props.scope, mineOnly.value);
  } catch (e) {
    console.error("职位统计加载失败", e);
  }
};

const fetchTags = async () => {
  try {
    tagOptions.value = await tagApi.list(false, "job_category");
  } catch (e) {
    console.error("职位分类加载失败", e);
    tagOptions.value = [];
  }
};

const reload = () => {
  page.value = 1;
  void fetchList();
};

const setStatus = (key: JobStatus | "") => {
  activeStatus.value = key;
  reload();
};

const setTag = (slug: string) => {
  activeTag.value = slug;
  reload();
};

let keywordTimer: ReturnType<typeof setTimeout> | undefined;
const onKeywordInput = () => {
  if (keywordTimer) clearTimeout(keywordTimer);
  keywordTimer = setTimeout(reload, 300);
};

const onPageChange = (next: number) => {
  page.value = next;
  void fetchList();
};

// ---- 表单 ----
const drawerVisible = ref(false);
const editingId = ref<string | null>(null);

const emptyForm = () => ({
  title: "",
  company: "",
  /** 公司头像地址；空串表示恢复默认（品牌图 / 首字占位） */
  company_logo: "",
  employment_type: "",
  location: "",
  salary_min: undefined as number | undefined,
  salary_max: undefined as number | undefined,
  degree_required: "",
  skills: [] as string[],
  description: "",
  deadline: "",
  tag_ids: [] as string[]
});

const form = ref(emptyForm());

const openCreate = () => {
  editingId.value = null;
  form.value = emptyForm();
  drawerVisible.value = true;
};

const openEdit = (row: Job) => {
  editingId.value = row.id;
  form.value = {
    title: row.title,
    company: row.company,
    company_logo: row.company_logo ?? "",
    employment_type: row.employment_type ?? "",
    location: row.location ?? "",
    salary_min: row.salary_min ?? undefined,
    salary_max: row.salary_max ?? undefined,
    degree_required: row.degree_required ?? "",
    skills: [...row.skills],
    description: row.description,
    deadline: row.deadline ?? "",
    tag_ids: row.tags.map((t) => t.id)
  };
  drawerVisible.value = true;
};

const buildPayload = (status?: JobStatus): JobPayload => ({
  title: form.value.title.trim(),
  company: form.value.company.trim(),
  company_logo: form.value.company_logo.trim() || null,
  employment_type: form.value.employment_type || null,
  location: form.value.location.trim() || null,
  salary_min: form.value.salary_min ?? null,
  salary_max: form.value.salary_max ?? null,
  degree_required: form.value.degree_required || null,
  skills: form.value.skills,
  description: form.value.description,
  deadline: form.value.deadline || null,
  tag_ids: form.value.tag_ids,
  ...(status ? { status } : {})
});

const logoUploading = ref(false);
/** 选图即上传，返回地址暂存在表单里，保存职位时才写入（同公司同步） */
const onLogoPick = async (file: File) => {
  if (file.size > 2 * 1024 * 1024) {
    ElMessage.warning("图片不能超过 2MB");
    return false;
  }
  logoUploading.value = true;
  try {
    const res = await jobApi.uploadCompanyLogo(file);
    form.value.company_logo = res.logo_url;
    ElMessage.success("头像已上传，保存职位后生效");
  } catch (e) {
    console.error("公司头像上传失败", e);
  } finally {
    logoUploading.value = false;
  }
  // 阻止 el-upload 自己发请求
  return false;
};

/** 跳到投递跟进页并过滤到该职位（教师端专属入口，管理员用职位页自带页签） */
const goApplicants = (row: Job): void => {
  if (!isTeacher.value) return;
  void router.push({ path: "/teacher/applications", query: { job: row.id } });
};

const handleSubmit = async (mode: "draft" | "published" | "keep") => {
  if (!form.value.title.trim() || !form.value.company.trim()) {
    ElMessage.warning("请填写职位名称与公司");
    return;
  }
  if (
    form.value.salary_min !== undefined &&
    form.value.salary_max !== undefined &&
    form.value.salary_min > form.value.salary_max
  ) {
    ElMessage.warning("最低薪资不能高于最高薪资");
    return;
  }
  saving.value = true;
  try {
    if (editingId.value) {
      await jobApi.update(props.scope, editingId.value, buildPayload());
      ElMessage.success("已保存");
    } else {
      await jobApi.create(props.scope, buildPayload(mode === "keep" ? "draft" : mode));
      ElMessage.success(mode === "published" ? "职位已发布，学生端立即可见" : "已存为草稿");
    }
    drawerVisible.value = false;
    await Promise.all([fetchList(), fetchStats()]);
  } catch (e) {
    console.error("保存职位失败", e);
  } finally {
    saving.value = false;
  }
};

const handlePublish = async (row: Job) => {
  try {
    await jobApi.publish(props.scope, row.id);
    ElMessage.success("已上架");
    await Promise.all([fetchList(), fetchStats()]);
  } catch (e) {
    console.error("上架失败", e);
  }
};

const handleClose = async (row: Job) => {
  try {
    await jobApi.close(props.scope, row.id);
    ElMessage.success("已下架，学生端不再展示");
    await Promise.all([fetchList(), fetchStats()]);
  } catch (e) {
    console.error("下架失败", e);
  }
};

const handleDelete = async (row: Job) => {
  try {
    await jobApi.remove(props.scope, row.id);
    ElMessage.success("已删除");
    await Promise.all([fetchList(), fetchStats()]);
  } catch (e) {
    console.error("删除失败", e);
  }
};

// 仅管理端可见：教师端没有标签字典的写权限，不提供跨端入口
const goTags = () => router.push("/admin/tags");

onMounted(async () => {
  await Promise.all([fetchTags(), fetchStats()]);
  await fetchList();
});
</script>

<style lang="scss" scoped>
.hero-tabs { flex-wrap: wrap; gap: 8px; overflow: hidden; }
.tb-divider { width: 1px; height: 18px; background: color-mix(in srgb, var(--el-border-color) 60%, transparent); flex: none; }
.total-tip { font-size: 12px; color: var(--el-text-color-secondary); white-space: nowrap; }

.kind-tabs { display: flex; gap: 6px; flex-wrap: wrap; }
.kind-tab {
  padding: 4px 12px; border: 1px solid var(--el-border-color-light); border-radius: 8px;
  background: transparent; color: var(--el-text-color-regular); font: inherit; font-size: 13px;
  cursor: pointer; transition: all 0.18s;
  &:hover { border-color: var(--el-color-primary); color: var(--el-color-primary); }
  &.active { background: var(--el-color-primary); border-color: var(--el-color-primary); color: #fff; }
}

.table-card { padding: 14px 14px 10px; }
.jb-table { flex: 1; min-height: 0; }

.job-cell { display: flex; flex-direction: column; gap: 2px; }
.job-cell-with-logo { display: flex; align-items: center; gap: 10px; min-width: 0; }
.job-logo {
  width: 34px; height: 34px; flex: none; border-radius: 8px; object-fit: cover;
  background: var(--el-fill-color); border: 1px solid color-mix(in srgb, var(--el-border-color) 60%, transparent);
}
.job-cell-text { display: flex; flex-direction: column; gap: 2px; min-width: 0; }
.job-title { font-weight: 600; color: var(--el-text-color-primary); }
.job-company { font-size: 12px; color: var(--el-text-color-secondary); }

.tag-list { display: flex; flex-wrap: wrap; gap: 4px; }
.tag-chip {
  padding: 0 8px; border: 1px solid; border-radius: 10px; font-size: 12px; line-height: 20px;
}
.dot { display: inline-block; width: 8px; height: 8px; border-radius: 50%; margin-right: 6px; vertical-align: middle; }
.muted { font-size: 12px; color: var(--el-text-color-secondary); }
.muted-sm { font-size: 12px; color: var(--el-text-color-secondary); line-height: 1.6; }

.pager { flex: 0 0 auto; display: flex; justify-content: flex-end; margin-top: 8px; }

.form-hint { width: 100%; margin-top: 4px; font-size: 12px; color: var(--el-text-color-secondary); }

.logo-field { display: flex; align-items: center; gap: 12px; width: 100%; }
.logo-field-main { min-width: 0; flex: 1; }
.logo-field-actions { display: flex; align-items: center; gap: 10px; }
.drawer-footer { display: flex; justify-content: flex-end; gap: 8px; }
</style>
