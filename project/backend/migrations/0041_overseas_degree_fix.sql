-- 0041: 修正海外院校专业的学位类型。
-- 背景：0040 第 3 步按专业名映射时未排除海外院校，导致 海外院校的
-- 数据科学/软件工程/人工智能/信息系统/信息工程/统计学 等专业被覆盖为学硕/专硕。
-- 海外院校（level='overseas'）统一应为「海外硕士」。

UPDATE majors m
SET degree_type = '海外硕士', updated_at = now()
FROM institutions i
WHERE i.id = m.institution_id
  AND i.level = 'overseas'
  AND m.degree_type IS DISTINCT FROM '海外硕士';
