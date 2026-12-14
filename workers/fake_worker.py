import asyncio
import grpc
import inference_pb2
import inference_pb2_grpc

class FakeWorker(inference_pb2_grpc.InferenceServicer):
    async def Generate(self, request, context):
        await asyncio.sleep(0.2) #pretending to run a model
        return inference_pb2.GenerateResponse(
            request_id = request.request_id
            text=f"echo: {request.prompt}",
        )

async def main():
    server = grpc.aio.server()
    inference_pb2_grpc.add_InferenceServicer_to_server(FakeWorker(), server)
    server.add_insecure_port("127.0.0.1:50052")
    await server.start()
    print("fake worker listening on :50052", flush=True)
    await server.wait_for_termination()


if __name__ == "__main__":
    asyncio.run(main())