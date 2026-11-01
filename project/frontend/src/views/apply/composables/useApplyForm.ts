import { ref, reactive, computed } from "vue";
import { useRouter, useRoute } from "vue-router";
import { ElMessage, type FormInstance, type FormRules } from "element-plus";
import {
  getApplyItemApi,
  getApplyTrackApi,
  getApplyFaqApi,
  submitApplyApi,
  type ApplyItem,
  type ApplyTrackNode,
  type ApplyFaq
} from "@/api/apply.ts";

/** 办理申请逻辑：表单数据、校验规则、提交结果、进度与 FAQ 数据 */
export function useApplyForm() {
  const router = useRouter();
  const route = useRoute();

  const applyItem = ref<ApplyItem | null>(null);
  const formRef = ref<FormInstance>();
  const formData = reactive<Record<string, any>>({});
  const fileListMap = reactive<Record<string, any[]>>({});

  const formRules = computed<FormRules>(() => {
    const rules: FormRules = {};
    applyItem.value?.fields.forEach((f) => {
      if (f.required) {
        rules[f.key] = [
          {
            required: true,
            message: `请输入${f.label}`,
            trigger: f.type === "select" || f.type === "date" || f.type === "daterange" ? "change" : "blur"
          }
        ];
      }
    });
    return rules;
  });

  const submitting = ref<boolean>(false);
  const submitted = ref<boolean>(false);
  const submitResult = reactive<{ apply_no: string; estimate_finish_time: string; track_url: string }>({
    apply_no: "",
    estimate_finish_time: "",
    track_url: ""
  });

  const trackNodes = ref<ApplyTrackNode[]>([]);
  const faqList = ref<ApplyFaq[]>([]);

  /** 加载事项详情 */
  const loadApplyItem = async () => {
    const itemId = (route.query.id as string) || "leave";
    try {
      applyItem.value = await getApplyItemApi(itemId);
      applyItem.value.fields.forEach((f) => {
        if (f.default !== undefined) formData[f.key] = f.default;
      });
    } catch (e) {
      ElMessage.error("加载事项失败");
    }
  };

  /** 加载进度 */
  const loadTrack = async () => {
    try {
      trackNodes.value = await getApplyTrackApi("current");
    } catch (e) {
      /* 忽略 */
    }
  };

  /** 加载 FAQ */
  const loadFaq = async () => {
    try {
      faqList.value = await getApplyFaqApi(applyItem.value?.id || "");
    } catch (e) {
      /* 忽略 */
    }
  };

  /** 提交申请 */
  const handleSubmit = async () => {
    if (!formRef.value) return;
    try {
      await formRef.value.validate();
      submitting.value = true;
      const res = await submitApplyApi({
        item_id: applyItem.value?.id || "",
        form_data: { ...formData }
      });
      submitResult.apply_no = res.apply_no;
      submitResult.estimate_finish_time = res.estimate_finish_time;
      submitResult.track_url = res.track_url;
      submitted.value = true;
      ElMessage.success("申请提交成功");
    } catch (e) {
      /* 校验失败 */
    } finally {
      submitting.value = false;
    }
  };

  /** 取消 */
  const handleCancel = () => {
    router.back();
  };

  /** 查看进度 */
  const handleViewProgress = () => {
    router.push(submitResult.track_url || "/portal");
  };

  /** 继续办理 */
  const handleReset = () => {
    submitted.value = false;
    Object.keys(formData).forEach((k) => delete formData[k]);
    loadApplyItem();
  };

  return {
    applyItem,
    formRef,
    formData,
    fileListMap,
    formRules,
    submitting,
    submitted,
    submitResult,
    trackNodes,
    faqList,
    loadApplyItem,
    loadTrack,
    loadFaq,
    handleSubmit,
    handleCancel,
    handleViewProgress,
    handleReset
  };
}