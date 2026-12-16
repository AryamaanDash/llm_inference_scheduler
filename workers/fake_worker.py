import asyncio
import grpc
import inference_pb2
import inference_pb2_grpc
import argparse

class FakeWorker(inference_pb2_grpc.InferenceServicer):
    def __init__(self, port, delay):
        self.port = port
        self.delay = delay
        self.slots = asyncio.Semaphore(1)

    async def Generate(self, request, context):
        async with self.slots:
            await asyncio.sleep(self.delay)
        return inference_pb2.GenerateResponse(
            request_id = request.request_id,
            text = f"[{self.port}] echo: {request.prompt}"
        )


async def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--port", type=int, default=50052)
    parser.add_argument("--delay", type = float, default = 0.2)
    args = parser.parse_args()

    server = grpc.aio.server()
    inference_pb2_grpc.add_InferenceServicer_to_server(
        FakeWorker(args.port, args.delay), server
    )
    server.add_insecure_port(f"127.0.0.1:{args.port}")
    await server.start()
    print(f"fake worker listening on :{args.port}", flush = True)
    await server.wait_for_termination()

if __name__ == "__main__":
    asyncio.run(main())