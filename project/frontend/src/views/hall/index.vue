<template>
  <div class="p-16px">
    <el-card shadow="never" class="hall-card">
      <template #header>
        <div class="flex flex-items-center flex-justify-between flex-wrap-wrap gap-12px">
          <span class="hall-title">{{ $t('views.hall.title') }}</span>
          <el-input
            v-model="keyword"
            class="hall-search"
            :placeholder="$t('views.hall.placeholder')"
            :prefix-icon="Search"
            clearable
            @input="handleSearch"
          />
        </div>
      </template>

      <el-tabs v-model="activeCategory" @tab-change="handleCategoryChange">
        <el-tab-pane v-for="cat in categories" :key="cat.key" :label="cat.label" :name="cat.key" />
      </el-tabs>

      <div v-loading="loading" class="m-t-8px">
        <el-empty v-if="!items.length" :description="$t('views.hall.empty')" />
        <el-row v-else :gutter="16">
          <el-col v-for="item in items" :key="item.id" :xs="24" :sm="12" :md="8" :lg="6" class="m-b-16px">
            <el-card class="hall-item" shadow="hover" @click="handleApply(item.id)">
              <div class="hall-item-icon">
                <el-icon :size="28"><component :is="iconMap[item.icon] || Document" /></el-icon>
              </div>
              <div class="hall-item-name">{{ item.title }}</div>
              <div class="hall-item-desc">{{ item.description }}</div>
              <div class="flex flex-items-center flex-justify-between m-t-12px">
                <span class="hall-item-count">{{ item.handler_count }} {{ $t('views.hall.label.doneCount') }}</span>
                <el-button type="primary" size="small" round @click.stop="handleApply(item.id)">{{ $t('views.hall.btn.goApply') }}</el-button>
              </div>
            </el-card>
          </el-col>
        </el-row>
      </div>
    </el-card>
  </div>
</template>

<script setup lang="ts">
import { ref, onMounted } from "vue";
import { useRouter } from "vue-router";
import { ElMessage } from "element-plus";
import { useI18n } from "vue-i18n";
import {
  Search,
  EditPen,
  Document,
  View,
  GoldMedal,
  Coin,
  House,
  Tools,
  Calendar,
  CircleCheck,
  Promotion
} from "@element-plus/icons-vue";
import { getHallCategoriesApi, getHallItemsApi, type HallCategory, type HallItem } from "@/api/hall/index.ts";

const router = useRouter();
const { t } = useI18n();
const loading = ref(false);
const categories = ref<HallCategory[]>([]);
const items = ref<HallItem[]>([]);
const activeCategory = ref("all");
const keyword = ref("");

const iconMap: Record<string, any> = {
  EditPen,
  Document,
  View,
  GoldMedal,
  Coin,
  House,
  Tools,
  Calendar,
  CircleCheck,
  Promotion
};

const loadCategories = async () => {
  try {
    categories.value = await getHallCategoriesApi();
  } catch (e: unknown) {
    ElMessage.error((e instanceof Error && e.message) || t('views.hall.msg.loadCategoryFail'));
  }
};

const loadItems = async () => {
  loading.value = true;
  try {
    items.value = await getHallItemsApi({ category: activeCategory.value, keyword: keyword.value });
  } catch (e: unknown) {
    ElMessage.error((e instanceof Error && e.message) || t('views.hall.msg.loadListFail'));
  } finally {
    loading.value = false;
  }
};

const handleCategoryChange = () => loadItems();
const handleSearch = () => loadItems();
const handleApply = (id: string) => router.push(`/apply/${id}`);

onMounted(async () => {
  await loadCategories();
  await loadItems();
});
</script>

<style lang="scss" scoped>
.hall-card { border-radius: 10px; }
.hall-title { font-size: 16px; font-weight: 600; color: var(--el-text-color-primary); }
.hall-search { width: 260px; }
.hall-item { border-radius: 10px; cursor: pointer; height: 100%; }
.hall-item-icon {
  width: 48px; height: 48px; border-radius: 10px;
  display: flex; align-items: center; justify-content: center;
  background: var(--el-color-primary-light-9); color: var(--el-color-primary);
  margin-bottom: 12px;
}
.hall-item-name { font-size: 15px; font-weight: 600; color: var(--el-text-color-primary); }
.hall-item-desc { font-size: 12px; color: var(--el-text-color-secondary); margin-top: 6px; line-height: 1.5; min-height: 36px; }
.hall-item-count { font-size: 12px; color: var(--el-text-color-secondary); }
</style>