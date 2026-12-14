import asyncio
import sys
import time
from pathlib import Path

import grpc

sys.path.insert(0, str(Path(__file__).parent.parent / "workers"))
import inference_pb2
import inference_pb2_grpc


async def one(stub, i):
    start = time.perf_counter()
    await stub.Generate(
        inference_pb2.GenerateRequest(request_id=str(i), prompt="hi"), timeout=5
    )
    return (time.perf_counter() - start) * 1000


async def main():
    async with grpc.aio.insecure_channel("127.0.0.1:50051") as channel:
        stub = inference_pb2_grpc.InferenceStub(channel)
        times = sorted(await asyncio.gather(*(one(stub, i) for i in range(100))))
    print(f"p50 {times[49]:.0f} ms, p99 {times[98]:.0f} ms")


asyncio.run(main())