import asyncio
import sys
from collections import Counter

import grpc
import inference_pb2
import inference_pb2_grpc

async def send(stub, i):
    request = inference_pb2.GenerateRequest(request_id = str(i), prompt = "hi")
    try:
        reply = await stub.Generate(request, timeout=10)
        return reply.text
    except grpc.aio.AioRpcError as e:
        return e.code().name

async def main():
    count = int(sys.argv[1])
    async with grpc.aio.insecure_channel("127.0.0.1:50051") as channel:
        stub = inference_pb2_grpc.InferenceStub(channel)
        results = await asyncio.gather(*[send(stub, i) for i in range(count)])
    for outcome, n in sorted(Counter(results).items()):
        print(f"{n:4}  {outcome}")

asyncio.run(main())