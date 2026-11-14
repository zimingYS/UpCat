<template>
  <div class="admin-shell is-flow">
    <AdminHero :title="$t('menu.admin.side.site')" :subtitle="$t('siteAdmin.sub')">
      <template #actions>
        <span v-if="dirty" class="sa-dirty">
          <i />
          {{ $t("siteAdmin.unsaved") }}
        </span>
        <el-button type="primary" :loading="saving" @click="saveAll">{{ $t("siteAdmin.save") }}</el-button>
      </template>

      <template #stats>
        <AdminStat :value="wallOptions.length" :label="$t('siteAdmin.lib')" />
        <AdminStat :value="menuCount" :label="$t('siteAdmin.tabMenus')" />
        <AdminStat :value="enabledPageCount" :label="$t('siteAdmin.tabPages')" />
      </template>

      <template #toolbar>
        <div class="admin-hero__toolbar-left">
          <div class="admin-tabs">
            <button
              v-for="tb in TABS"
              :key="tb.key"
              type="button"
              class="admin-tab"
              :class="{ 'is-active': tab === tb.key }"
              @click="tab = tb.key"
            >
              {{ $t(tb.label) }}
            </button>
          </div>
        </div>
        <div class="admin-hero__toolbar-right">
          <Transition name="sa-fade">
            <span v-if="appliedPulse" class="sa-applied">
              <el-icon><CircleCheck /></el-icon>{{ $t("siteAdmin.applied") }}
            </span>
          </Transition>
        </div>
      </template>
    </AdminHero>

    <!-- ============ 壁纸 ============ -->
    <template v-if="tab === 'wallpaper'">
      <section class="admin-surface sa-card sa-assign">
        <header class="sa-card__head">
          <div class="sa-card__title">
            <h2>{{ $t("siteAdmin.tabWallpaper") }}</h2>
            <p>{{ $t("siteAdmin.wallpaperTip") }}</p>
          </div>
        </header>

        <div class="sa-slot-grid">
          <button
            v-for="slot in SLOTS"
            :key="slot.key"
            type="button"
            class="sa-slot"
            @click="openPicker(slot.key)"
          >
            <span class="sa-slot__shot">
              <img :src="slotSrc(slot.key)" :alt="slotName(slot.key)" />
              <span class="sa-slot__badge">{{ $t(slot.label) }}</span>
              <span class="sa-slot__edit">{{ $t("siteAdmin.wallChange") }}</span>
            </span>
            <span class="sa-slot__foot">
              <span class="sa-slot__name">{{ slotName(slot.key) }}</span>
              <span class="sa-slot__hint">{{ $t(slot.tip) }}</span>
            </span>
          </button>
        </div>
      </section>

      <section class="admin-surface sa-card sa-lib">
        <header class="sa-card__head">
          <div class="sa-card__title">
            <h2>{{ $t("siteAdmin.lib") }}</h2>
            <p>{{ $t("siteAdmin.libHint") }} · {{ $t("siteAdmin.libCount", { n: wallOptions.length }) }}</p>
          </div>
          <div class="sa-head-ops">
            <el-button v-if="hiddenBuiltinCount > 0" text size="small" @click="restoreBuiltins">
              {{ $t("siteAdmin.restoreBuiltins", { n: hiddenBuiltinCount }) }}
            </el-button>
            <el-button class="sa-upload-btn" :loading="uploading" @click="pickFile">
              <el-icon><Upload /></el-icon>{{ uploading ? $t("siteAdmin.uploading") : $t("siteAdmin.upload") }}
            </el-button>
          </div>
        </header>

        <div class="sa-lib-grid">
          <figure
            v-for="w in wallOptions"
            :key="w.id"
            class="sa-tile"
            :class="{ 'is-default': draft.wallpapers.defaultMain === w.id }"
          >
            <div class="sa-tile__shot">
              <img :src="w.src" :alt="nameOf(w)" />
              <span class="sa-tile__uses">
                <em v-if="draft.wallpapers.defaultLogin === w.id">{{ $t("siteAdmin.wallLogin") }}</em>
                <em v-if="draft.wallpapers.defaultMain === w.id">{{ $t("siteAdmin.wallMain") }}</em>
              </span>
            </div>
            <figcaption class="sa-tile__cap">
              <span class="sa-tile__name">{{ nameOf(w) }}</span>
            </figcaption>
            <!-- 操作条常显（此前藏在 hover 里，内置壁纸又没有删除按钮，等于找不到） -->
            <div class="sa-tile__acts">
              <button
                type="button"
                class="sa-act"
                :class="{ on: draft.wallpapers.defaultLogin === w.id }"
                :title="$t('siteAdmin.useLogin')"
                @click="assignTo('defaultLogin', w)"
              >
                <el-icon><House /></el-icon>
              </button>
              <button
                type="button"
                class="sa-act"
                :class="{ on: draft.wallpapers.defaultMain === w.id }"
                :title="$t('siteAdmin.useMain')"
                @click="assignTo('defaultMain', w)"
              >
                <el-icon><Monitor /></el-icon>
              </button>
              <button
                type="button"
                class="sa-act is-danger"
                :title="$t('siteAdmin.deleteWall')"
                @click="removeWallpaper(w)"
              >
                <el-icon><Delete /></el-icon>
              </button>
            </div>
          </figure>

          <button type="button" class="sa-tile sa-tile--add" :disabled="uploading" @click="pickFile">
            <el-icon class="sa-plus"><Plus /></el-icon>
            <span>{{ uploading ? $t("siteAdmin.uploading") : $t("siteAdmin.upload") }}</span>
          </button>
        </div>
        <input ref="fileRef" type="file" accept="image/jpeg,image/png,image/webp" hidden @change="onFileChange" />
      </section>
    </template>

    <!-- ============ 菜单 ============ -->
    <section v-show="tab === 'menus'" class="admin-surface sa-card sa-menus">
      <header class="sa-card__head">
        <div class="sa-card__title">
          <h2>{{ $t("siteAdmin.tabMenus") }}</h2>
          <p>{{ $t("siteAdmin.visibleTip") }}</p>
        </div>
        <div class="sa-head-ops">
          <div class="admin-tabs">
            <button
              v-for="p in PORTALS"
              :key="p.key"
              type="button"
              class="admin-tab"
              :class="{ 'is-active': menuPortal === p.key }"
              @click="menuPortal = p.key"
            >
              {{ $t(p.label) }}
            </button>
          </div>
          <el-button size="small" @click="addMenu">{{ $t("siteAdmin.addMenu") }}</el-button>
          <el-button size="small" @click="resetPortalMenus">{{ $t("siteAdmin.resetMenus") }}</el-button>
        </div>
      </header>

      <TransitionGroup name="sa-row" tag="ul" class="sa-menu-list">
        <li v-for="(item, idx) in editMenus[menuPortal]" :key="item.key" class="sa-menu-row">
          <div class="sa-menu-ord">
            <el-icon class="sa-ord" :class="{ dim: idx === 0 }" @click="moveMenu(idx, -1)"><Top /></el-icon>
            <el-icon class="sa-ord" :class="{ dim: idx === editMenus[menuPortal].length - 1 }" @click="moveMenu(idx, 1)"><Bottom /></el-icon>
          </div>
          <span class="sa-menu-ico"><el-icon><component :is="iconComponent(item.icon || '')" /></el-icon></span>
          <div class="sa-menu-meta">
            <b>{{ item.title ? $t(item.title) : item.key }}</b>
            <code>{{ item.path || $t("siteAdmin.noPath") }}</code>
          </div>
          <div class="sa-menu-ops">
            <el-switch v-model="item.visible" size="small" />
            <button v-if="!item.builtin" type="button" class="sa-del" @click="removeMenu(idx)">
              <el-icon><Delete /></el-icon>
            </button>
          </div>
        </li>
      </TransitionGroup>
      <p v-if="!editMenus[menuPortal]?.length" class="sa-empty">{{ $t("siteAdmin.menuEmpty") }}</p>
    </section>

    <!-- ============ 页面 ============ -->
    <section v-show="tab === 'pages'" class="sa-pages">
      <article v-for="group in pageGroups" :key="group.portal" class="admin-surface sa-card">
        <header class="sa-card__head">
          <div class="sa-card__title">
            <h2>{{ $t(portalLabel(group.portal)) }}</h2>
            <p>{{ $t("siteAdmin.pagesTip") }}</p>
          </div>
        </header>
        <ul class="sa-page-list">
          <li v-for="pg in group.items" :key="pg.path" class="sa-page-row">
            <div class="sa-page-meta">
              <b>{{ $t(pg.title) }}</b>
              <code>{{ pg.path }}</code>
            </div>
            <el-switch
              :model-value="!draft.pages.disabled.includes(pg.path)"
              size="small"
              @update:model-value="(v: boolean) => togglePage(pg.path, v)"
            />
          </li>
          <li v-if="!group.items.length" class="sa-empty">{{ $t("siteAdmin.pagesEmpty") }}</li>
        </ul>
      </article>
    </section>

    <!-- 选择壁纸 -->
    <el-dialog v-model="pickerOpen" :title="$t('siteAdmin.pickTitle')" width="640" class="sa-dialog">
      <div class="sa-pick-grid">
        <button
          v-for="w in wallOptions"
          :key="w.id"
          type="button"
          class="sa-pick"
          :class="{ picked: draft.wallpapers[pickerScope] === w.id }"
          @click="chooseWallpaper(w.id)"
        >
          <img :src="w.src" :alt="nameOf(w)" />
          <span class="sa-pick__name">{{ nameOf(w) }}</span>
          <span v-if="draft.wallpapers[pickerScope] === w.id" class="sa-pick__check"><el-icon><Check /></el-icon></span>
        </button>
      </div>
      <template #footer>
        <div class="sa-pick-foot">
          <el-button text @click="chooseWallpaper('')">{{ $t("siteAdmin.pickFollow") }}</el-button>
          <span />
          <el-button @click="pickerOpen = false">{{ $t("siteAdmin.cancel") }}</el-button>
        </div>
      </template>
    </el-dialog>

    <!-- 新增菜单 -->
    <el-dialog v-model="addDialog" :title="$t('siteAdmin.addMenu')" width="440">
      <el-form label-width="76px" label-position="left">
        <el-form-item :label="$t('siteAdmin.fieldTitle')">
          <el-input v-model="addForm.title" :placeholder="$t('siteAdmin.fieldTitleTip')" maxlength="16" />
        </el-form-item>
        <el-form-item :label="$t('siteAdmin.fieldPath')">
          <el-input v-model="addForm.path" placeholder="/jobs" />
        </el-form-item>
        <el-form-item :label="$t('siteAdmin.fieldIcon')">
          <div class="sa-icon-pick">
            <button
              v-for="(comp, name) in MENU_ICONS"
              :key="name"
              type="button"
              class="sa-icon-opt"
              :class="{ picked: addForm.icon === name }"
              @click="addForm.icon = String(name)"
            >
              <el-icon><component :is="comp" /></el-icon>
            </button>
          </div>
        </el-form-item>
      </el-form>
      <template #footer>
        <el-button @click="addDialog = false">{{ $t("siteAdmin.cancel") }}</el-button>
        <el-button type="primary" @click="confirmAdd">{{ $t("siteAdmin.confirm") }}</el-button>
      </template>
    </el-dialog>
  </div>
</template>

<script setup lang="ts">
import { computed, onMounted, reactive, ref } from "vue";
import { ElMessage, ElMessageBox } from "element-plus";
import { Top, Bottom, House, Monitor, Delete, Plus, Upload, Check, CircleCheck } from "@element-plus/icons-vue";
import AdminHero from "@/components/admin/AdminHero.vue";
import AdminStat from "@/components/admin/AdminStat.vue";
import { useSiteStore, type MenuOverrideItem, type UploadedWallpaper } from "@/stores/modules/site.ts";
import { DEFAULT_MENUS, MENU_ICONS, iconComponent, type Portal } from "@/config/menus.ts";
import { wallpaperName, type WallpaperOption } from "@/config/wallpapers.ts";
import { saveSiteConfigApi, uploadWallpaperApi, deleteWallpaperApi, restoreBuiltinWallpapersApi } from "@/api/site.ts";
import { useI18n } from "vue-i18n";

const { t } = useI18n();
const siteStore = useSiteStore();

type Scope = "defaultLogin" | "defaultMain";

const TABS = [
  { key: "wallpaper", label: "siteAdmin.tabWallpaper" },
  { key: "menus", label: "siteAdmin.tabMenus" },
  { key: "pages", label: "siteAdmin.tabPages" }
] as const;

const PORTALS: { key: Portal; label: string }[] = [
  { key: "student", label: "siteAdmin.portalStudent" },
  { key: "teacher", label: "siteAdmin.portalTeacher" },
  { key: "admin", label: "siteAdmin.portalAdmin" }
];

const SLOTS: { key: Scope; label: string; tip: string }[] = [
  { key: "defaultLogin", label: "siteAdmin.wallLoginDefault", tip: "siteAdmin.wallLoginTip" },
  { key: "defaultMain", label: "siteAdmin.wallMainDefault", tip: "siteAdmin.wallMainTip" }
];

const tab = ref<(typeof TABS)[number]["key"]>("wallpaper");
const saving = ref(false);
const uploading = ref(false);
const appliedPulse = ref(false);
const fileRef = ref<HTMLInputElement>();

const draft = reactive<{ wallpapers: Record<Scope, string>; pages: { disabled: string[] } }>({
  wallpapers: { defaultLogin: "", defaultMain: "" },
  pages: { disabled: [] }
});

/** 菜单编辑副本（深度展开，避免直接改 store 数据） */
const editMenus = reactive<Record<Portal, MenuOverrideItem[]>>({ student: [], teacher: [], admin: [] });

const wallOptions = computed<WallpaperOption[]>(() => siteStore.wallpaperOptions);
const hiddenBuiltinCount = computed(() => siteStore.hiddenBuiltinCount);

const nameOf = (w: WallpaperOption) => wallpaperName(w, t);

/** 槽位预览：未指定时回退壁纸库第一张，保证卡片永远有图 */
const slotSrc = (key: Scope) =>
  siteStore.wallpaperSrcOf(draft.wallpapers[key] || wallOptions.value[0]?.id || "");

const slotName = (key: Scope) => {
  const id = draft.wallpapers[key] || wallOptions.value[0]?.id || "";
  const hit = wallOptions.value.find((w) => w.id === id);
  return hit ? nameOf(hit) : t("siteAdmin.wallFollowDefault");
};

/* ---------------- 载入 ---------------- */
const seedMenus = (portal: Portal) => {
  const fromServer = siteStore.config.menus?.[portal];
  const source: MenuOverrideItem[] =
    Array.isArray(fromServer) && fromServer.length
      ? fromServer.map((m) => ({ ...m }))
      : DEFAULT_MENUS[portal].map((m) => ({ ...m, visible: true, disabled: false }));
  editMenus[portal] = source;
};

/** 保存成功的基线（仅菜单/页面参与脏检查，壁纸是即时生效的） */
const baseline = ref("");

const snapshot = () =>
  JSON.stringify({
    menus: { student: editMenus.student, teacher: editMenus.teacher, admin: editMenus.admin },
    pages: draft.pages.disabled
  });

const load = () => {
  // 旧配置（default / login / main）由 store 的取值链自动归位到两个场景默认
  draft.wallpapers.defaultLogin = siteStore.wallpaperLogin;
  draft.wallpapers.defaultMain = siteStore.wallpaperMain;
  draft.pages.disabled = [...(siteStore.config.pages?.disabled ?? [])];
  (["student", "teacher", "admin"] as Portal[]).forEach(seedMenus);
  baseline.value = snapshot();
};

onMounted(async () => {
  await siteStore.fetch(true);
  load();
});

const dirty = computed(() => baseline.value !== snapshot());

/* ---------------- 壁纸：即时保存 ---------------- */
let commitTimer = 0;
let pulseTimer = 0;

const flashApplied = () => {
  appliedPulse.value = true;
  window.clearTimeout(pulseTimer);
  pulseTimer = window.setTimeout(() => (appliedPulse.value = false), 1600);
};

/** 连点合并：150ms 内的多次调整只发一次请求，始终提交最新草稿 */
const commitWallpapers = () => {
  window.clearTimeout(commitTimer);
  commitTimer = window.setTimeout(async () => {
    try {
      await saveSiteConfigApi({ wallpapers: { ...draft.wallpapers } });
      await siteStore.fetch(true);
      draft.wallpapers.defaultLogin = siteStore.wallpaperLogin;
      draft.wallpapers.defaultMain = siteStore.wallpaperMain;
      flashApplied();
    } catch {
      // request 拦截器已提示错误
    }
  }, 150);
};

const assignTo = (scope: Scope, w: WallpaperOption) => {
  draft.wallpapers[scope] = w.id;
  commitWallpapers();
};

/* 选择壁纸弹窗 */
const pickerOpen = ref(false);
const pickerScope = ref<Scope>("defaultLogin");
const openPicker = (scope: Scope) => {
  pickerScope.value = scope;
  pickerOpen.value = true;
};
const chooseWallpaper = (id: string) => {
  draft.wallpapers[pickerScope.value] = id;
  pickerOpen.value = false;
  commitWallpapers();
};

/* 上传：前端先压到长边 2560，避免 8MB 上限与首屏解码压力 */
const pickFile = () => fileRef.value?.click();

const compress = async (file: File): Promise<Blob> => {
  if (file.size <= 900 * 1024) return file;
  const url = URL.createObjectURL(file);
  try {
    const img = await new Promise<HTMLImageElement>((resolve, reject) => {
      const el = new Image();
      el.onload = () => resolve(el);
      el.onerror = reject;
      el.src = url;
    });
    const maxEdge = 2560;
    const scale = Math.min(1, maxEdge / Math.max(img.naturalWidth, img.naturalHeight));
    if (scale === 1 && file.size <= 3 * 1024 * 1024) return file;
    const canvas = document.createElement("canvas");
    canvas.width = Math.round(img.naturalWidth * scale);
    canvas.height = Math.round(img.naturalHeight * scale);
    const ctx = canvas.getContext("2d");
    if (!ctx) return file;
    ctx.drawImage(img, 0, 0, canvas.width, canvas.height);
    const blob = await new Promise<Blob | null>((resolve) => canvas.toBlob(resolve, "image/jpeg", 0.88));
    return blob ?? file;
  } catch {
    return file;
  } finally {
    URL.revokeObjectURL(url);
  }
};

const onFileChange = async (e: Event) => {
  const input = e.target as HTMLInputElement;
  const file = input.files?.[0];
  input.value = "";
  if (!file) return;
  uploading.value = true;
  try {
    const blob = await compress(file);
    const name = file.name.replace(/\.[^.]+$/, "") || "wallpaper";
    await uploadWallpaperApi(blob, `${name}.jpg`);
    await siteStore.fetch(true);
    ElMessage.success(t("siteAdmin.uploadDone"));
  } catch {
    // request 拦截器已提示错误
  } finally {
    uploading.value = false;
  }
};

const removeWallpaper = async (w: WallpaperOption) => {
  const builtin = !!w.builtin;
  try {
    await ElMessageBox.confirm(
      t(builtin ? "siteAdmin.deleteBuiltinConfirm" : "siteAdmin.deleteConfirm"),
      t("siteAdmin.deleteWall"),
      {
        type: "warning",
        confirmButtonText: t("siteAdmin.deleteWall"),
        cancelButtonText: t("siteAdmin.cancel")
      }
    );
  } catch {
    return;
  }
  try {
    const res = await deleteWallpaperApi(w.id);
    draft.wallpapers.defaultLogin = res.wallpapers?.defaultLogin || "";
    draft.wallpapers.defaultMain = res.wallpapers?.defaultMain || "";
    siteStore.config.wallpaperLib = (res.library ?? []) as UploadedWallpaper[];
    siteStore.config.wallpaperHidden = res.hidden ?? [];
    ElMessage.success(t("siteAdmin.deleteDone"));
  } catch {
    // 拦截器已提示
  }
};

/** 恢复被删除的内置壁纸（隐藏名单清空） */
const restoreBuiltins = async () => {
  try {
    await restoreBuiltinWallpapersApi();
    await siteStore.fetch(true);
    ElMessage.success(t("siteAdmin.restoreDone"));
  } catch {
    // 拦截器已提示
  }
};

/* ---------------- 菜单编辑 ---------------- */
const menuPortal = ref<Portal>("student");
const addDialog = ref(false);
const addForm = reactive({ title: "", path: "", icon: "Opportunity" });

const menuCount = computed(() => PORTALS.reduce((n, p) => n + (editMenus[p.key]?.length ?? 0), 0));

const moveMenu = (idx: number, delta: number) => {
  const list = editMenus[menuPortal.value];
  const next = idx + delta;
  if (next < 0 || next >= list.length) return;
  const tmp = list[idx]!;
  list[idx] = list[next]!;
  list[next] = tmp;
};

const removeMenu = (idx: number) => {
  editMenus[menuPortal.value].splice(idx, 1);
};

const addMenu = () => {
  addForm.title = "";
  addForm.path = "";
  addForm.icon = "Opportunity";
  addDialog.value = true;
};

const confirmAdd = () => {
  if (!addForm.title.trim() || !addForm.path.trim()) {
    ElMessage.warning(t("siteAdmin.addRequired"));
    return;
  }
  editMenus[menuPortal.value].push({
    key: `custom-${Date.now()}`,
    path: addForm.path.trim(),
    title: addForm.title.trim(),
    icon: addForm.icon,
    group: "",
    visible: true
  });
  addDialog.value = false;
};

const resetPortalMenus = () => {
  editMenus[menuPortal.value] = DEFAULT_MENUS[menuPortal.value].map((m) => ({
    ...m, visible: true, disabled: false
  }));
  ElMessage.success(t("siteAdmin.resetDone"));
};

/* ---------------- 页面开关 ---------------- */
const pageGroups = computed(() => {
  const rows = siteStore.pageRegistry();
  return PORTALS.map((p) => ({ portal: p.key, items: rows.filter((r) => r.portal === p.key) }));
});
const enabledPageCount = computed(
  () => siteStore.pageRegistry().filter((p) => !draft.pages.disabled.includes(p.path)).length
);
const portalLabel = (p: Portal) =>
  p === "student" ? "siteAdmin.portalStudent" : p === "teacher" ? "siteAdmin.portalTeacher" : "siteAdmin.portalAdmin";

const togglePage = (path: string, on: boolean) => {
  const list = draft.pages.disabled;
  const at = list.indexOf(path);
  if (on && at >= 0) list.splice(at, 1);
  if (!on && at < 0) list.push(path);
};

/* ---------------- 保存（菜单 + 页面） ---------------- */
const saveAll = async () => {
  saving.value = true;
  try {
    await saveSiteConfigApi({
      wallpapers: { ...draft.wallpapers },
      menus: {
        student: editMenus.student,
        teacher: editMenus.teacher,
        admin: editMenus.admin
      },
      pages: { disabled: draft.pages.disabled }
    });
    await siteStore.fetch(true);
    baseline.value = snapshot();
    ElMessage.success(t("siteAdmin.saved"));
  } catch {
    // request 拦截器已提示错误
  } finally {
    saving.value = false;
  }
};
</script>

<style lang="scss" scoped>
/* ---------- 页头 ---------- */
.sa-dirty {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  font-size: 12px;
  color: var(--el-color-warning);

  i {
    width: 6px;
    height: 6px;
    border-radius: 50%;
    background: var(--el-color-warning);
    box-shadow: 0 0 0 3px color-mix(in srgb, var(--el-color-warning) 18%, transparent);
  }
}

.sa-applied {
  display: inline-flex;
  align-items: center;
  gap: 4px;
  font-size: 12px;
  color: var(--el-color-success);
}

.sa-fade-enter-active,
.sa-fade-leave-active {
  transition: opacity 0.24s ease, transform 0.24s ease;
}
.sa-fade-enter-from,
.sa-fade-leave-to {
  opacity: 0;
  transform: translateY(-3px);
}

/* ---------- 卡片骨架 ---------- */
.sa-card {
  gap: 14px;
  padding: 18px 18px 20px;
}

.sa-card__head {
  display: flex;
  align-items: flex-start;
  justify-content: space-between;
  gap: 16px;
  flex-wrap: wrap;
}

.sa-card__title {
  min-width: 0;

  h2 {
    margin: 0;
    font-size: 15px;
    font-weight: 600;
    letter-spacing: -0.01em;
  }

  p {
    margin: 4px 0 0;
    font-size: 12.5px;
    line-height: 1.6;
    color: var(--el-text-color-secondary);
  }
}

.sa-head-ops {
  display: flex;
  align-items: center;
  gap: 8px;
  flex-wrap: wrap;
}

.sa-empty {
  margin: 0;
  padding: 22px 0;
  text-align: center;
  font-size: 13px;
  color: var(--el-text-color-secondary);
}

/* ---------- 壁纸分配 ---------- */
.sa-slot-grid {
  display: grid;
  /* 只有两个场景默认（登录页 / 主页面）：大图并排，留白更从容 */
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 16px;
}

.sa-slot {
  display: flex;
  flex-direction: column;
  padding: 0;
  border: 1px solid color-mix(in srgb, var(--el-border-color) 60%, transparent);
  border-radius: 18px;
  background: color-mix(in srgb, var(--el-bg-color) 92%, transparent);
  overflow: hidden;
  cursor: pointer;
  text-align: left;
  transition: transform 0.22s cubic-bezier(0.34, 1.1, 0.64, 1), box-shadow 0.22s ease, border-color 0.22s ease;

  &:hover {
    transform: translateY(-2px);
    border-color: color-mix(in srgb, var(--el-color-primary) 45%, transparent);
    box-shadow: 0 12px 26px -18px rgba(16, 24, 40, 0.5);

    .sa-slot__edit {
      opacity: 1;
    }
  }
}

.sa-slot__shot {
  position: relative;
  display: block;
  aspect-ratio: 16 / 9;
  background: var(--el-fill-color-light);

  img {
    width: 100%;
    height: 100%;
    object-fit: cover;
    display: block;
  }
}

.sa-slot__badge {
  position: absolute;
  top: 10px;
  left: 10px;
  padding: 3px 9px;
  border-radius: 999px;
  font-size: 11px;
  font-weight: 500;
  color: #fff;
  background: rgba(12, 16, 22, 0.42);
  backdrop-filter: blur(10px) saturate(160%);
  border: 1px solid rgba(255, 255, 255, 0.22);
}

.sa-slot__edit {
  position: absolute;
  right: 10px;
  bottom: 10px;
  padding: 4px 12px;
  border-radius: 999px;
  font-size: 11.5px;
  color: #fff;
  background: rgba(12, 16, 22, 0.46);
  border: 1px solid rgba(255, 255, 255, 0.24);
  backdrop-filter: blur(10px) saturate(160%);
  opacity: 0;
  transition: opacity 0.2s ease;
}

.sa-slot__foot {
  display: flex;
  flex-direction: column;
  gap: 2px;
  padding: 11px 13px 12px;
}

.sa-slot__name {
  font-size: 13.5px;
  font-weight: 600;
  color: var(--el-text-color-primary);
}

.sa-slot__hint {
  font-size: 11.5px;
  color: var(--el-text-color-secondary);
}

/* ---------- 壁纸库 ---------- */
.sa-lib-grid {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(186px, 1fr));
  gap: 14px;
}

.sa-tile {
  margin: 0;
  display: flex;
  flex-direction: column;
  border-radius: 16px;
  overflow: hidden;
  background: color-mix(in srgb, var(--el-bg-color) 92%, transparent);
  border: 1px solid color-mix(in srgb, var(--el-border-color) 60%, transparent);
  transition: transform 0.2s ease, box-shadow 0.2s ease, border-color 0.2s ease;

  &:hover {
    transform: translateY(-2px);
    box-shadow: 0 14px 28px -22px rgba(16, 24, 40, 0.6);
  }

  &.is-default {
    border-color: color-mix(in srgb, var(--el-color-primary) 52%, transparent);
  }
}

.sa-tile__shot {
  position: relative;
  aspect-ratio: 16 / 9;
  background: var(--el-fill-color-light);

  img {
    width: 100%;
    height: 100%;
    object-fit: cover;
    display: block;
  }
}

.sa-tile__uses {
  position: absolute;
  top: 8px;
  right: 8px;
  display: flex;
  gap: 4px;

  em {
    font-style: normal;
    font-size: 10.5px;
    padding: 1px 6px;
    border-radius: 999px;
    color: #fff;
    background: rgba(12, 16, 22, 0.46);
    border: 1px solid rgba(255, 255, 255, 0.22);
    backdrop-filter: blur(8px);
  }
}

/* 操作条：常显的四枚图标按钮（悬停才出现=用户找不到删除） */
.sa-tile__acts {
  display: grid;
  grid-template-columns: repeat(4, 1fr);
  gap: 4px;
  padding: 0 9px 9px;
}

.sa-act {
  display: grid;
  place-items: center;
  height: 26px;
  padding: 0;
  border: 1px solid color-mix(in srgb, var(--el-border-color) 70%, transparent);
  border-radius: 8px;
  background: color-mix(in srgb, var(--el-fill-color-lighter) 70%, transparent);
  color: var(--el-text-color-regular);
  cursor: pointer;
  transition: background 0.16s ease, color 0.16s ease, border-color 0.16s ease;

  .el-icon {
    font-size: 14px;
  }

  &:hover {
    color: var(--el-color-primary);
    border-color: color-mix(in srgb, var(--el-color-primary) 55%, transparent);
    background: color-mix(in srgb, var(--el-color-primary) 10%, transparent);
  }

  &.on {
    color: var(--el-color-primary);
    border-color: color-mix(in srgb, var(--el-color-primary) 55%, transparent);
    background: color-mix(in srgb, var(--el-color-primary) 16%, transparent);
  }

  &.is-danger:hover {
    color: var(--el-color-danger);
    border-color: color-mix(in srgb, var(--el-color-danger) 55%, transparent);
    background: color-mix(in srgb, var(--el-color-danger) 12%, transparent);
  }
}

.sa-tile__cap {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
  padding: 9px 11px 7px;
}

.sa-tile__name {
  font-size: 12.5px;
  font-weight: 500;
  color: var(--el-text-color-primary);
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

/* 上传占位格 */
.sa-tile--add {
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  gap: 6px;
  min-height: 122px;
  border: 1.5px dashed color-mix(in srgb, var(--el-border-color) 85%, transparent);
  background: color-mix(in srgb, var(--el-fill-color-lighter) 55%, transparent);
  color: var(--el-text-color-secondary);
  font-size: 12.5px;
  cursor: pointer;
  transition: border-color 0.2s ease, color 0.2s ease, background 0.2s ease;

  &:hover:not(:disabled) {
    border-color: var(--el-color-primary);
    color: var(--el-color-primary);
    background: color-mix(in srgb, var(--el-color-primary) 6%, transparent);
  }

  .sa-plus {
    font-size: 20px;
  }
}

.sa-upload-btn {
  border-radius: 10px;
}

/* ---------- 菜单 ---------- */
.sa-menu-list {
  list-style: none;
  margin: 0;
  padding: 0;
}

.sa-menu-row {
  display: flex;
  align-items: center;
  gap: 12px;
  padding: 10px 8px;
  border-bottom: 1px solid color-mix(in srgb, var(--el-border-color) 28%, transparent);

  &:last-child {
    border-bottom: none;
  }

  &:hover {
    background: color-mix(in srgb, var(--el-fill-color-light) 55%, transparent);
    border-radius: 12px;
  }
}

.sa-menu-ord {
  display: flex;
  flex-direction: column;
  gap: 2px;
}

.sa-ord {
  font-size: 13px;
  color: var(--el-text-color-regular);
  cursor: pointer;

  &.dim {
    opacity: 0.22;
    cursor: default;
  }

  &:not(.dim):hover {
    color: var(--el-color-primary);
  }
}

.sa-menu-ico {
  display: grid;
  place-items: center;
  width: 32px;
  height: 32px;
  border-radius: 10px;
  color: var(--el-color-primary);
  background: color-mix(in srgb, var(--el-color-primary) 10%, transparent);
  flex: none;
}

.sa-menu-meta {
  flex: 1;
  min-width: 0;
  display: flex;
  align-items: baseline;
  gap: 10px;

  b {
    font-size: 13.5px;
    font-weight: 600;
  }

  code {
    font-size: 11.5px;
    color: var(--el-text-color-secondary);
  }
}

.sa-menu-ops {
  display: flex;
  align-items: center;
  gap: 10px;
}

.sa-del {
  display: grid;
  place-items: center;
  width: 26px;
  height: 26px;
  padding: 0;
  border: 0;
  border-radius: 8px;
  background: transparent;
  color: var(--el-text-color-secondary);
  cursor: pointer;

  &:hover {
    color: var(--el-color-danger);
    background: color-mix(in srgb, var(--el-color-danger) 12%, transparent);
  }
}

.sa-row-move {
  transition: transform 0.2s ease;
}

/* ---------- 页面 ---------- */
.sa-pages {
  display: grid;
  grid-template-columns: repeat(auto-fit, minmax(300px, 1fr));
  gap: 12px;
}

.sa-page-list {
  list-style: none;
  margin: 0;
  padding: 0;
}

.sa-page-row {
  display: flex;
  align-items: center;
  gap: 10px;
  padding: 9px 6px;
  border-bottom: 1px solid color-mix(in srgb, var(--el-border-color) 26%, transparent);

  &:last-child {
    border-bottom: none;
  }
}

.sa-page-meta {
  flex: 1;
  min-width: 0;
  display: flex;
  flex-direction: column;
  gap: 1px;

  b {
    font-size: 13px;
    font-weight: 550;
  }

  code {
    font-size: 11px;
    color: var(--el-text-color-secondary);
  }
}

/* ---------- 选择壁纸弹窗 ---------- */
.sa-pick-grid {
  display: grid;
  grid-template-columns: repeat(3, minmax(0, 1fr));
  gap: 12px;
  max-height: 52vh;
  overflow-y: auto;
  padding: 2px;
}

.sa-pick {
  position: relative;
  padding: 0;
  border: 2px solid transparent;
  border-radius: 14px;
  overflow: hidden;
  background: var(--el-fill-color-light);
  cursor: pointer;
  transition: border-color 0.18s ease, transform 0.18s ease;

  img {
    display: block;
    width: 100%;
    aspect-ratio: 16 / 9;
    object-fit: cover;
  }

  &__name {
    display: block;
    padding: 7px 9px 8px;
    font-size: 12px;
    text-align: left;
    color: var(--el-text-color-regular);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  &__check {
    position: absolute;
    top: 7px;
    right: 7px;
    display: grid;
    place-items: center;
    width: 20px;
    height: 20px;
    border-radius: 50%;
    color: #fff;
    font-size: 12px;
    background: var(--el-color-primary);
  }

  &:hover {
    transform: translateY(-1px);
  }

  &.picked {
    border-color: var(--el-color-primary);
  }
}

.sa-pick-foot {
  display: flex;
  align-items: center;
  justify-content: space-between;
}

/* ---------- 图标选择 ---------- */
.sa-icon-pick {
  display: flex;
  flex-wrap: wrap;
  gap: 6px;
  max-height: 148px;
  overflow: auto;
}

.sa-icon-opt {
  width: 34px;
  height: 34px;
  border-radius: 9px;
  border: 1px solid var(--el-border-color);
  display: grid;
  place-items: center;
  cursor: pointer;
  background: var(--el-bg-color);

  &.picked {
    border-color: var(--el-color-primary);
    color: var(--el-color-primary);
  }
}

@media (max-width: 900px) {
  .sa-slot-grid {
    grid-template-columns: 1fr;
  }

  .sa-pick-grid {
    grid-template-columns: repeat(2, minmax(0, 1fr));
  }
}
</style>
