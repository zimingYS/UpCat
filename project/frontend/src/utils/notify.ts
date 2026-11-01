// 工具类提示信息
import { ElNotification, ElMessageBox, ElMessage } from "element-plus";
import i18n from '@/languages/index.ts';

type MessageType = "primary" | "info" | "success" | "error" | "warning";

/** 封装任意提示类型通知，默认info */
export function notifyNotice(message: string, title = i18n.global.t("msg.remind"), duration = 2000, type: MessageType = "info", parseHtml = false) {
  ElNotification.closeAll();
  ElNotification({ message, title, type, duration, showClose: true, dangerouslyUseHTMLString: parseHtml });
}

/** 封装提示通知，默认success */
export function notifyNoticeSuccess(message: string, title = i18n.global.t("msg.remind"), duration = 2000, type: MessageType = "success", parseHtml = false) {
  ElNotification.closeAll();
  ElNotification({ message, type, title, duration, showClose: true, dangerouslyUseHTMLString: parseHtml });
}

/** 封装提示通知，默认error */
export function notifyNoticeError(message: string, title = i18n.global.t("msg.remind"), duration = 2000, type: MessageType = "error", parseHtml = false) {
  ElNotification.closeAll();
  ElNotification({ message, type, title, duration, showClose: true, dangerouslyUseHTMLString: parseHtml });
}

/** 封装提示通知，默认warning */
export function notifyNoticeWarning(message: string, title = i18n.global.t("msg.remind"), duration = 2000, type: MessageType = "warning", parseHtml = false) {
  ElNotification.closeAll();
  ElNotification({ message, title, type, duration, showClose: true, dangerouslyUseHTMLString: parseHtml });
}

/** 封装提示信息，默认info */
export function notifyMsg(message: string, plain = true, duration = 2000, type: MessageType = "info", parseHtml = false) {
  ElMessage.closeAll();
  ElMessage({ message, plain, duration, type, showClose: true, dangerouslyUseHTMLString: parseHtml });
}

/** 封装提示信息，默认primary */
export function notifyMsgPrimary(message: string, plain = true, duration = 2000, type: MessageType = "primary", parseHtml = false) {
  ElMessage.closeAll();
  ElMessage({ message, plain, duration, type, showClose: true, dangerouslyUseHTMLString: parseHtml });
}

/** 封装提示信息，默认success */
export function notifyMsgSuccess(message: string, plain = true, duration = 2000, type: MessageType = "success", parseHtml = false) {
  ElMessage.closeAll();
  ElMessage({ message, plain, duration, type, showClose: true, dangerouslyUseHTMLString: parseHtml });
}

/** 封装提示信息，默认error */
export function notifyMsgError(message: string, plain = true, duration = 2000, type: MessageType = "error", parseHtml = false) {
  ElMessage.closeAll();
  ElMessage({ message, plain, duration, type, showClose: true, dangerouslyUseHTMLString: parseHtml });
}

/** 封装提示信息，默认warning */
export function notifyMsgWarning(message: string, plain = true, duration = 2000, type: MessageType = "warning", parseHtml = false) {
  ElMessage.closeAll();
  ElMessage({ message, plain, duration, type, showClose: true, dangerouslyUseHTMLString: parseHtml });
}

/** 封装提示信息，默认info */
export function notifyMsgInfo(message: string, plain = true, duration = 2000, type: MessageType = "info", parseHtml = false) {
  ElMessage.closeAll();
  ElMessage({ message, plain, duration, type, showClose: true, dangerouslyUseHTMLString: parseHtml });
}

/** 封装确认信息，默认warning */
export function notifyConfirm(
  message: string = "您确定进行关闭么？",
  title: string = "温馨提示：",
  confirmButtonText: string = "确定",
  cancelButtonText: string = "取消",
  type: string = "warning"
): Promise<boolean> {
  return new Promise((resolve, reject) => {
    ElMessageBox.confirm(message, title, {
      confirmButtonText, cancelButtonText, type, draggable: true, dangerouslyUseHTMLString: true
    } as any) // any: element-plus MessageBoxOptions 类型兼容
      .then(() => resolve(true))
      .catch(() => reject(false));
  });
}