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

// ---- 公司头像（DiceBear 抽象几何图形，非文字） ----
export const companyLogo = (company: string): string =>
  `https://api.dicebear.com/7.x/shapes/svg?seed=${encodeURIComponent(company)}&backgroundType=gradientLinear&radius=12`;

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