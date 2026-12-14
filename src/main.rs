use std::time::Duration;

use tonic::transport::{Channel, Endpoint, Server};
use tonic::{Request, Response, Status};

pub mod pb {
    tonic::include_proto!("pitwall");
}

use pb::inference_client::InferenceClient;
use pb::inference_server::{Inference, InferenceServer};
use pb::{GenerateRequest, GenerateResponse};

struct Gateway {
    worker: InferenceClient<Channel>,
}

#[tonic::async_trait]
impl Inference for Gateway {
    async fn generate(
        &self,
        request: Request<GenerateRequest>,
    ) -> Result<Response<GenerateResponse>, Status> {
        // Cloning is cheap: clones share one connection.
        let mut worker = self.worker.clone();
        worker.generate(request.into_inner()).await
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let channel = Endpoint::from_static("http://127.0.0.1:50052")
        .timeout(Duration::from_secs(2))
        .connect_lazy();
    let gateway = Gateway {
        worker: InferenceClient::new(channel),
    };

    let addr = "127.0.0.1:50051".parse()?;
    println!("gateway listening on {addr}");
    Server::builder()
        .add_service(InferenceServer::new(gateway))
        .serve(addr)
        .await?;
    Ok(())
}