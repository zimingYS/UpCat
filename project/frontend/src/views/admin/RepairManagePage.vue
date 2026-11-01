<template>
  <div class="p-16px">
    <!-- 顶部筛选 -->
    <el-card shadow="never" class="m-b-16px">
      <div class="flex flex-items-center gap-12px flex-wrap-wrap">
        <el-select v-model="filter.status" placeholder="状态" clearable class="w-120px" @change="handleSearch">
          <el-option label="待受理" value="待受理" />
          <el-option label="处理中" value="处理中" />
          <el-option label="已派单" value="已派单" />
          <el-option label="已完成" value="已完成" />
          <el-option label="已驳回" value="已驳回" />
        </el-select>
        <el-select v-model="filter.category" placeholder="类别" clearable class="w-120px" @change="handleSearch">
          <el-option v-for="c in categories" :key="c" :label="c" :value="c" />
        </el-select>
        <el-select v-model="filter.campus" placeholder="校区" clearable class="w-140px" @change="handleSearch">
          <el-option v-for="c in campuses" :key="c" :label="c" :value="c" />
        </el-select>
        <el-date-picker
          v-model="filter.dateRange"
          type="daterange"
          range-separator="至"
          start-placeholder="开始日期"
          end-placeholder="结束日期"
          value-format="YYYY-MM-DD"
          class="w-260px"
          @change="handleSearch"
        />
        <el-input v-model="filter.keyword" placeholder="工单号/标题" :prefix-icon="Search" clearable class="w-200px" @keyup.enter="handleSearch" />
        <el-button :icon="Refresh" @click="handleSearch">刷新</el-button>
      </div>
    </el-card>

    <!-- 工单列表 -->
    <el-card shadow="never">
      <el-table :data="repairList" stripe border>
        <el-table-column prop="no" label="工单号" width="140" />
        <el-table-column prop="title" label="标题" min-width="180" show-overflow-tooltip />
        <el-table-column prop="category" label="类别" width="90" />
        <el-table-column prop="campus" label="校区" width="110" />
        <el-table-column prop="status" label="状态" width="100">
          <template #default="{ row }">
            <el-tag :type="statusType(row.status)">{{ row.status }}</el-tag>
          </template>
        </el-table-column>
        <el-table-column prop="submitter" label="提交人" width="100" />
        <el-table-column prop="time" label="提交时间" width="160" />
        <el-table-column label="操作" width="160" fixed="right">
          <template #default="{ row }">
            <el-button v-if="row.status === '待受理' || row.status === '处理中'" link type="primary" @click="openProcess(row)">处理</el-button>
            <el-button link type="primary" @click="openDetail(row)">详情</el-button>
          </template>
        </el-table-column>
      </el-table>
      <div class="flex flex-justify-end m-t-16px">
        <el-pagination
          v-model:current-page="page.current"
          v-model:page-size="page.size"
          :total="page.total"
          :page-sizes="[10, 20, 50]"
          layout="total, sizes, prev, pager, next, jumper"
          @size-change="loadList"
          @current-change="loadList"
        />
      </div>
    </el-card>

    <!-- 处理对话框 -->
    <el-dialog v-model="processVisible" title="工单处理" width="640px">
      <div v-if="currentRepair">
        <el-descriptions :column="2" border class="m-b-16px">
          <el-descriptions-item label="工单号">{{ currentRepair.no }}</el-descriptions-item>
          <el-descriptions-item label="标题">{{ currentRepair.title }}</el-descriptions-item>
          <el-descriptions-item label="类别">{{ currentRepair.category }}</el-descriptions-item>
          <el-descriptions-item label="校区">{{ currentRepair.campus }}</el-descriptions-item>
          <el-descriptions-item label="提交人">{{ currentRepair.submitter }}</el-descriptions-item>
          <el-descriptions-item label="当前状态">{{ currentRepair.status }}</el-descriptions-item>
        </el-descriptions>
        <el-form ref="processFormRef" :model="processForm" :rules="processRules" label-width="100px">
          <el-form-item label="状态变更" prop="status">
            <el-select v-model="processForm.status" placeholder="选择新状态" class="w-100%">
              <el-option label="处理中" value="处理中" />
              <el-option label="已派单" value="已派单" />
              <el-option label="已完成" value="已完成" />
              <el-option label="已驳回" value="已驳回" />
            </el-select>
          </el-form-item>
          <el-form-item label="分派人员" prop="assignee">
            <el-select v-model="processForm.assignee" placeholder="选择分派人员" filterable class="w-100%">
              <el-option v-for="p in staffList" :key="p" :label="p" :value="p" />
            </el-select>
          </el-form-item>
          <el-form-item label="处理备注" prop="remark">
            <el-input v-model="processForm.remark" type="textarea" :rows="4" placeholder="请输入处理备注" />
          </el-form-item>
        </el-form>
      </div>
      <template #footer>
        <el-button @click="processVisible = false">取消</el-button>
        <el-button type="primary" @click="handleProcessSubmit">提交</el-button>
      </template>
    </el-dialog>

    <!-- 详情对话框 -->
    <el-dialog v-model="detailVisible" title="工单详情" width="720px">
      <div v-if="currentRepair">
        <el-descriptions :column="2" border>
          <el-descriptions-item label="工单号">{{ currentRepair.no }}</el-descriptions-item>
          <el-descriptions-item label="标题">{{ currentRepair.title }}</el-descriptions-item>
          <el-descriptions-item label="类别">{{ currentRepair.category }}</el-descriptions-item>
          <el-descriptions-item label="校区">{{ currentRepair.campus }}</el-descriptions-item>
          <el-descriptions-item label="提交人">{{ currentRepair.submitter }}</el-descriptions-item>
          <el-descriptions-item label="联系电话">{{ currentRepair.phone }}</el-descriptions-item>
          <el-descriptions-item label="提交时间">{{ currentRepair.time }}</el-descriptions-item>
          <el-descriptions-item label="状态">
            <el-tag :type="statusType(currentRepair.status)">{{ currentRepair.status }}</el-tag>
          </el-descriptions-item>
          <el-descriptions-item label="问题描述" :span="2">{{ currentRepair.description }}</el-descriptions-item>
        </el-descriptions>
        <div class="m-t-16px text-14px font-600 m-b-12px">事件历史</div>
        <el-timeline>
          <el-timeline-item
            v-for="(e, idx) in currentRepair.events"
            :key="idx"
            :timestamp="e.time"
            :type="e.type"
          >
            {{ e.content }}
          </el-timeline-item>
        </el-timeline>
      </div>
      <template #footer>
        <el-button @click="detailVisible = false">关闭</el-button>
      </template>
    </el-dialog>
  </div>
</template>

<script setup lang="ts">
import { ref, reactive, onMounted } from "vue";
import { ElMessage, ElMessageBox } from "element-plus";
import type { FormInstance } from "element-plus";
import { Search, Refresh } from "@element-plus/icons-vue";

interface RepairEvent {
  time: string;
  type: string;
  content: string;
}

interface RepairRow {
  id: number | string;
  no?: string;
  title?: string;
  status: string;
  events: RepairEvent[];
  [key: string]: unknown;
}

const categories = ["水电", "网络", "家具", "门窗", "空调", "其他"];
const campuses = ["主校区", "理工校区", "医学校区", "文科校区"];
const staffList = ["张师傅", "李师傅", "王师傅", "赵师傅", "钱师傅"];

const filter = reactive({
  status: "",
  category: "",
  campus: "",
  dateRange: [] as string[],
  keyword: ""
});
const page = reactive({ current: 1, size: 10, total: 0 });

const repairList = ref([
  {
    id: 1, no: "WX20240910001", title: "宿舍水龙头漏水", category: "水电", campus: "主校区",
    status: "待受理", submitter: "张三", phone: "13800138000", time: "2024-09-10 08:12",
    description: "3号楼402宿舍洗手台水龙头持续漏水，已影响正常使用。",
    events: [
      { time: "2024-09-10 08:12", type: "primary", content: "工单提交" }
    ]
  },
  {
    id: 2, no: "WX20240910002", title: "校园网无法连接", category: "网络", campus: "理工校区",
    status: "处理中", submitter: "李四", phone: "13900139000", time: "2024-09-10 09:35",
    description: "图书馆三楼校园网无法连接，重启路由器无效。",
    events: [
      { time: "2024-09-10 09:35", type: "primary", content: "工单提交" },
      { time: "2024-09-10 10:00", type: "success", content: "已分派给网络中心王师傅" }
    ]
  },
  {
    id: 3, no: "WX20240909007", title: "教室桌椅损坏", category: "家具", campus: "主校区",
    status: "已完成", submitter: "王五", phone: "13700137000", time: "2024-09-09 15:20",
    description: "教学楼A栋301教室第5排座椅靠背损坏。",
    events: [
      { time: "2024-09-09 15:20", type: "primary", content: "工单提交" },
      { time: "2024-09-09 16:00", type: "success", content: "已分派给后勤李师傅" },
      { time: "2024-09-10 09:00", type: "success", content: "维修完成，工单关闭" }
    ]
  }
]);

const statusType = (s: string) => {
  const map: Record<string, string> = { 待受理: "warning", 处理中: "primary", 已派单: "info", 已完成: "success", 已驳回: "danger" };
  return map[s] || "info";
};

const handleSearch = () => {
  page.current = 1;
  loadList();
};

const loadList = () => {
  // TODO: api.repair.list({ ...filter, page: page.current, size: page.size })
  page.total = repairList.value.length;
};

// 处理
const processVisible = ref(false);
const currentRepair = ref<RepairRow | null>(null);
const processFormRef = ref<FormInstance>();
const processForm = reactive({ status: "", assignee: "", remark: "" });
const processRules = {
  status: [{ required: true, message: "请选择新状态", trigger: "change" }],
  remark: [{ required: true, message: "请输入处理备注", trigger: "blur" }]
};

const openProcess = (row: RepairRow) => {
  currentRepair.value = row;
  processForm.status = "";
  processForm.assignee = "";
  processForm.remark = "";
  processVisible.value = true;
};

const handleProcessSubmit = async () => {
  if (!processFormRef.value) return;
  await processFormRef.value.validate();
  await ElMessageBox.confirm("确认提交工单处理？", "提示", { type: "warning" });
  if (!currentRepair.value) return;
  // TODO: api.repair.process({ id: currentRepair.value.id, ...processForm })
  currentRepair.value.status = processForm.status;
  currentRepair.value.events.push({
    time: new Date().toLocaleString(),
    type: "success",
    content: `状态变更为【${processForm.status}】${processForm.assignee ? "，分派给" + processForm.assignee : ""}：${processForm.remark}`
  });
  ElMessage.success("处理成功");
  processVisible.value = false;
};

// 详情
const detailVisible = ref(false);
const openDetail = (row: RepairRow) => {
  currentRepair.value = row;
  detailVisible.value = true;
};

onMounted(() => {
  loadList();
});
</script>