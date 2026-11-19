//! 招聘求职用例：职位、投递流转、简历。

// 组同名子模块经 glob 门面保留旧路径 crate::application::job::*
#[allow(clippy::module_inception)]
pub mod job;
pub mod job_flow;
pub mod resume;

pub use job::*;
