/**
 * useTableQuery —— 列表页统一数据层
 *
 * 解决的问题：
 *   1. 分页 / 筛选 / 加载态 / 错误态 / 空态，每个列表页都要重写一遍
 *   2. 快速翻页时旧请求后返回，把新数据覆盖掉（竞态）
 *   3. 从详情页返回列表时丢失筛选条件
 *
 * 用法：
 *   const { list, total, loading, filters, pagination, search, reset, refresh } =
 *     useTableQuery({
 *       fetcher: fetchSchoolList,          // (params) => Promise<{ list, total }>
 *       defaultFilters: { keyword: "", level: "", province: "" },
 *       pageSize: 12
 *     });
 *
 * 模板：
 *   <el-table :data="list" v-loading="loading" />
 *   <el-pagination v-bind="pagination" @change="pagination.onChange" />
 */
import { computed, onMounted, reactive, ref, type ComputedRef, type Ref } from "vue";

export interface PageParams {
  page: number;
  page_size: number;
}

export interface PageResult<T> {
  list: T[];
  total: number;
}

export type TableFetcher<T, F> = (params: F & PageParams) => Promise<PageResult<T>>;

export interface UseTableQueryOptions<T, F extends Record<string, unknown>> {
  fetcher: TableFetcher<T, F>;
  defaultFilters?: F;
  pageSize?: number;
  /** 是否在 onMounted 自动拉取，默认 true */
  immediate?: boolean;
  /** 请求成功后的二次加工，例如给行数据补状态文案 */
  transform?: (rows: T[]) => T[];
}

export interface PaginationBinding {
  currentPage: number;
  pageSize: number;
  total: number;
  layout: string;
  background: boolean;
  pageSizes: number[];
  onChange: () => void;
}

export function useTableQuery<T, F extends Record<string, unknown> = Record<string, unknown>>(
  options: UseTableQueryOptions<T, F>
) {
  const { fetcher, defaultFilters, pageSize: initialPageSize = 10, immediate = true, transform } = options;

  const list = ref([]) as Ref<T[]>;
  const total = ref(0);
  const loading = ref(false);
  const error = ref<Error | null>(null);
  const page = ref(1);
  const pageSize = ref(initialPageSize);
  const filters = reactive({ ...(defaultFilters ?? {}) }) as F;

  /** 请求序号：只有最后一次发出的请求允许写入结果，避免快速翻页时数据错位 */
  let seq = 0;

  const isEmpty = computed(() => !loading.value && !error.value && list.value.length === 0);

  const load = async (): Promise<void> => {
    const current = ++seq;
    loading.value = true;
    error.value = null;
    try {
      const res = await fetcher({ ...(filters as F), page: page.value, page_size: pageSize.value } as F & PageParams);
      if (current !== seq) return;
      const rows = res?.list ?? [];
      list.value = transform ? transform(rows) : rows;
      total.value = res?.total ?? 0;
    } catch (e) {
      if (current !== seq) return;
      error.value = e instanceof Error ? e : new Error(String(e));
      list.value = [];
      total.value = 0;
    } finally {
      if (current === seq) loading.value = false;
    }
  };

  /** 条件变化时重置到第一页再查 */
  const search = async (): Promise<void> => {
    page.value = 1;
    await load();
  };

  /** 恢复默认条件 */
  const reset = async (): Promise<void> => {
    if (defaultFilters) {
      Object.keys(filters as Record<string, unknown>).forEach((k) => {
        delete (filters as Record<string, unknown>)[k];
      });
      Object.assign(filters as Record<string, unknown>, defaultFilters);
    }
    page.value = 1;
    await load();
  };

  /** 保持当前页刷新，用于增删改后的回读 */
  const refresh = load;

  const setPage = async (next: number): Promise<void> => {
    if (next === page.value) return;
    page.value = next;
    await load();
  };

  const setPageSize = async (next: number): Promise<void> => {
    pageSize.value = next;
    page.value = 1;
    await load();
  };

  const pagination: ComputedRef<PaginationBinding> = computed(() => ({
    currentPage: page.value,
    pageSize: pageSize.value,
    total: total.value,
    layout: "total, sizes, prev, pager, next, jumper",
    background: true,
    pageSizes: [10, 12, 20, 50],
    onChange: () => {
      void load();
    }
  }));

  if (immediate) {
    onMounted(() => {
      void load();
    });
  }

  return {
    list,
    total,
    loading,
    error,
    isEmpty,
    page,
    pageSize,
    filters,
    pagination,
    search,
    reset,
    refresh,
    setPage,
    setPageSize
  };
}
