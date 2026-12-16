use std::time::Duration;

use std::sync::atomic::{AtomicUsize, Ordering};
use tonic::transport::{Channel, Endpoint, Server};
use tonic::{Code, Request, Response, Status};

pub mod pb {
    tonic::include_proto!("pitwall");
}

use pb::inference_client::InferenceClient;
use pb::inference_server::{Inference, InferenceServer};
use pb::{GenerateRequest, GenerateResponse};

struct Gateway {
    workers: Vec<InferenceClient<Channel>>,
    next: AtomicUsize,
}

impl Gateway {
    fn pick_worker(&self) -> InferenceClient<Channel>{
        let n = self.next.fetch_add(1, Ordering::Relaxed);
        self.workers[n % self.workers.len()].clone()
    }
}

#[tonic::async_trait]
impl Inference for Gateway {
    async fn generate(
        &self,
        request: Request<GenerateRequest>,
    ) -> Result<Response<GenerateResponse>, Status> {
        // Cloning is cheap: clones share one connection.
        let mut worker = self.pick_worker();
        worker
            .generate(request.into_inner())
            .await
            .map_err(|status| match status.code() {
                Code::Cancelled => Status::deadline_exceeded("worker timed out"),
                _=> status,
            })
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let ports: Vec<u16> = std::env::args()
    .skip(1)
    .map(|arg| arg.parse())
    .collect::<Result<_, _>>()?;
    if ports.is_empty() {
        return Err("usage: llm_inference_scheduler <worker-port>...".into());
    }

    let mut workers = Vec::new();
    for port in ports {
        let channel = Endpoint::from_shared(format!("http://127.0.0.1:{port}"))?
            .timeout(Duration::from_secs(2))
            .connect_lazy();
        workers.push(InferenceClient::new(channel));
    }
    let gateway = Gateway {
        workers,
        next: AtomicUsize::new(0),
    };
    let addr = "127.0.0.1:50051".parse()?;
    println!("gateway listening on {addr}");
    Server::builder()
        .add_service(InferenceServer::new(gateway))
        .serve(addr)
        .await?;
    Ok(())
}