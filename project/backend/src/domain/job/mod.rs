//! 招聘求职领域：职位、投递流转、简历与技能匹配。

// 组同名子模块经 glob 门面保留旧路径 crate::domain::job::*
#[allow(clippy::module_inception)]
pub mod job;
pub mod job_flow;
pub mod matching;
pub mod resume;

pub use job::*;
