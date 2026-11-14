/**
 * 职位广场工具：序号映射 / 公司头像 / AI 匹配度
 */
import type { Job } from "@/api/job.ts";

// ---- 序号映射（module-level，列表页构建，详情页查询） ----
const seqToId = new Map<string, string>();
const idToSeq = new Map<string, string>();

/** 用全列表构建序号映射（01, 02, ...），仅在列表变大时重建避免筛选覆盖 */
export const buildSeqMap = (jobs: Job[]) => {
  if (jobs.length <= idToSeq.size) return;
  seqToId.clear();
  idToSeq.clear();
  jobs.forEach((j, i) => {
    const seq = String(i + 1).padStart(2, "0");
    seqToId.set(seq, j.id);
    idToSeq.set(j.id, seq);
  });
};

export const getJobIdBySeq = (seq: string): string | undefined => seqToId.get(seq);
export const getSeqByJobId = (id: string): string => idToSeq.get(id) ?? "01";

// ---- 公司头像：本地真实 logo 优先（frontend/public/company-logos/），未收录公司回退本地生成的字标 ----
/** 公司名 → 本地 logo 文件名（含集团简称别名与扩展名，按 jobs.company 精确匹配） */
const COMPANY_LOGO_MAP: Record<string, string> = {
  京东: "jd.png",
  京东科技: "jd.png",
  华为: "huawei.png",
  哔哩哔哩: "bilibili.png",
  商汤科技: "sensetime.png",
  字节跳动: "bytedance.png",
  小米: "xiaomi.png",
  小米集团: "xiaomi.png",
  小红书: "xiaohongshu.png",
  快手: "kuaishou.png",
  拼多多: "pinduoduo.png",
  滴滴: "didi.png",
  百度: "baidu.png",
  知乎: "zhihu.png",
  网易: "netease163.png",
  美团: "meituan.png",
  腾讯: "tencent.png",
  蚂蚁集团: "antgroup.png",
  阿里巴巴: "alibaba.png",
  携程旅行: "ctrip.svg",
  海康威视: "hikvision.svg",
  联想集团: "lenovo.svg",
  科大讯飞: "iflytek.svg",
  启明信息: "qiming.svg",
  用友网络: "yonyou.svg"
};

/** 兜底头像色调表（与主题协调的品牌感色板） */
const FALLBACK_HUES = [212, 16, 152, 262, 36, 190, 330, 96];
const hueOf = (company: string) => {
  let h = 0;
  for (let i = 0; i < company.length; i++) h = (h * 31 + company.charCodeAt(i)) >>> 0;
  return FALLBACK_HUES[h % FALLBACK_HUES.length];
};

/** 未收录公司：本地生成圆角字标 SVG（不依赖外网，国内环境 dicebear 经常加载失败导致「没有头像」） */
const fallbackLogo = (company: string): string => {
  const char = company.trim().charAt(0) || "?";
  const hue = hueOf(company);
  const svg =
    `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 96 96">` +
    `<rect width="96" height="96" rx="20" fill="hsl(${hue} 62% 52%)"/>` +
    `<text x="48" y="62" font-family="PingFang SC,Microsoft YaHei,Arial,sans-serif" font-size="40" font-weight="700" fill="#fff" text-anchor="middle">${char}</text>` +
    `</svg>`;
  return `data:image/svg+xml,${encodeURIComponent(svg)}`;
};

export const companyLogo = (company: string): string => {
  const key = company?.trim();
  if (key && COMPANY_LOGO_MAP[key]) return `/company-logos/${COMPANY_LOGO_MAP[key]}`;
  return fallbackLogo(company ?? "");
};

// ---- AI 智能匹配度（多维度：技能+薪资+学历+地域） ----
const STUDENT_SKILLS = ["Python", "Java", "Linux", "MySQL", "Git", "Vue", "React", "TypeScript", "JavaScript", "HTML", "CSS", "C++", "Go"];
const PREFERRED_CITIES = ["北京", "上海", "深圳", "杭州", "武汉", "南京"];

export interface MatchResult {
  score: number;
  level: "high" | "mid" | "low";
  hitSkills: string[];
  reasons: string[];
}

export const calcMatch = (job: Job): MatchResult => {
  const hitSkills = job.skills.filter(s =>
    STUDENT_SKILLS.some(ss =>
      ss.toLowerCase().includes(s.toLowerCase()) || s.toLowerCase().includes(ss.toLowerCase())
    )
  );
  const skillScore = job.skills.length ? (hitSkills.length / job.skills.length) * 40 : 15;
  const salaryMid = ((job.salary_min ?? 0) + (job.salary_max ?? 0)) / 2;
  const salaryScore = salaryMid >= 15 && salaryMid <= 35 ? 25 : salaryMid > 35 ? 18 : 12;
  const eduScore = !job.degree_required || job.degree_required === "本科" || job.degree_required === "不限"
    ? 20 : job.degree_required === "硕士" ? 12 : 5;
  const cityScore = PREFERRED_CITIES.includes(job.location ?? "") ? 15 : 8;
  const score = Math.min(99, Math.round(skillScore + salaryScore + eduScore + cityScore));
  const level: "high" | "mid" | "low" = score >= 75 ? "high" : score >= 50 ? "mid" : "low";

  const reasons: string[] = [];
  if (job.skills.length) reasons.push(`技能命中 ${hitSkills.length}/${job.skills.length}（${hitSkills.join("、") || "暂无"}）`);
  reasons.push(`薪资区间 ${job.salary_text}，期望匹配度 ${Math.round((salaryScore / 25) * 100)}%`);
  if (PREFERRED_CITIES.includes(job.location ?? "")) reasons.push("意向城市命中");
  if (eduScore >= 20) reasons.push("学历要求匹配");

  return { score, level, hitSkills, reasons };
};

export const matchLabel = (level: "high" | "mid" | "low") =>
  ({ high: "高匹配", mid: "中匹配", low: "低匹配" })[level];

export const matchColor = (level: "high" | "mid" | "low") =>
  ({ high: "#409EFF", mid: "#E6A23C", low: "#909399" })[level];