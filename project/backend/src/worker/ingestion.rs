//! 进程内入库 Worker：轮询领取、阶段推进、失败重试与优雅停机。
//!
//! 默认并发 1（可配 1–2）；无任务时按 `poll → 2× → 4× → 上限 5s` 退避；
//! 收到停机信号后停止领取，当前任务自然结束，超时由心跳回收机制兜底。

use std::sync::Arc;
use std::time::Duration;

use tokio::sync::watch;

use crate::application::ingestion::IngestionService;

const MAX_BACKOFF_MS: u64 = 5000;
const DB_RETRY_MS: u64 = 5000;

pub struct IngestionWorker {
    service: Arc<IngestionService>,
    concurrency: usize,
    poll_interval_ms: u64,
    stale_seconds: u64,
}

impl IngestionWorker {
    pub fn new(
        service: Arc<IngestionService>,
        concurrency: usize,
        poll_interval_ms: u64,
        stale_seconds: u64,
    ) -> Self {
        Self {
            service,
            concurrency: concurrency.clamp(1, 2),
            poll_interval_ms: poll_interval_ms.max(500),
            stale_seconds,
        }
    }

    /// 启动并发槽并等待停机信号；返回时所有槽已停止。
    pub async fn run(self, shutdown: watch::Receiver<bool>) {
        let mut handles = Vec::with_capacity(self.concurrency);
        for slot in 0..self.concurrency {
            let service = self.service.clone();
            let shutdown = shutdown.clone();
            let poll_interval_ms = self.poll_interval_ms;
            let stale_seconds = self.stale_seconds;
            handles.push(tokio::spawn(async move {
                run_slot(service, shutdown, slot, poll_interval_ms, stale_seconds).await;
            }));
        }

        for handle in handles {
            if let Err(err) = handle.await {
                tracing::error!(error = %err, "入库 Worker 槽异常退出");
            }
        }
        tracing::info!("入库 Worker 已停止");
    }
}

async fn run_slot(
    service: Arc<IngestionService>,
    mut shutdown: watch::Receiver<bool>,
    slot: usize,
    poll_interval_ms: u64,
    stale_seconds: u64,
) {
    tracing::info!(slot = slot, "入库 Worker 槽启动");
    let mut delay_ms = 0u64;

    loop {
        if *shutdown.borrow() {
            break;
        }

        tokio::select! {
            changed = shutdown.changed() => {
                if changed.is_err() || *shutdown.borrow() {
                    break;
                }
            }
            _ = tokio::time::sleep(Duration::from_millis(delay_ms)) => {
                if let Err(err) = service.reclaim_stale(stale_seconds).await {
                    tracing::warn!(error = err.message(), slot = slot, "回收过期任务失败");
                }

                match service.claim_next().await {
                    Ok(Some(job)) => {
                        tracing::info!(job_id = %job.id, document_id = %job.document_id, "领取入库任务");
                        if let Err(err) = service.process_job(job).await {
                            tracing::warn!(error = err.message(), slot = slot, "入库任务执行异常");
                        }
                        delay_ms = poll_interval_ms;
                    }
                    Ok(None) => {
                        delay_ms = next_backoff(delay_ms, poll_interval_ms);
                    }
                    Err(err) => {
                        tracing::warn!(error = err.message(), slot = slot, "领取任务失败，退避后重试");
                        delay_ms = DB_RETRY_MS;
                    }
                }
            }
        }
    }

    tracing::info!(slot = slot, "入库 Worker 槽停止领取");
}

fn next_backoff(current: u64, base: u64) -> u64 {
    if current == 0 {
        return base;
    }
    current.saturating_mul(2).min(MAX_BACKOFF_MS.max(base))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn backoff_grows_and_caps() {
        assert_eq!(next_backoff(0, 2000), 2000);
        assert_eq!(next_backoff(2000, 2000), 4000);
        assert_eq!(next_backoff(4000, 2000), 5000);
        assert_eq!(next_backoff(5000, 2000), 5000);
    }
}
