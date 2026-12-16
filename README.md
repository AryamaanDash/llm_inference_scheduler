This project is an LLM Inference Scheduler which sits between users and many GPU machines that run a language model. Basically, this scheduler decides which machine gets each request, when, and what happens if something goes wrong.

The main struggles with this project are identifying varying costs for requests, identifying slow or failing machines, and load balancing machines.

Real examples of this project include the routing layers behind ChatGPT, Claude, vLLM's router, and NVIDIA Dynamo.

This is the architecture:

```
                                      ┌──────────┐
                                ┌────▶│ worker 1 │
┌─────────────┐   ┌─────────┐   │     └──────────┘
│   client    │   │ gateway │   │     ┌──────────┐
│ (load_test) │──▶│ (Rust)  │───┼────▶│ worker 2 │   (fake model in Python)
└─────────────┘   └─────────┘   │     └──────────┘
                                │     ┌──────────┐
                                └────▶│ worker 3 │
                                      └──────────┘
```

The workers stand in for the GPU machines.
There is a gateway scheduler.
There is a load tester which is just currently a stand-in.

The whole plan for this project:

1. Gateway forwards to one worker
2. Spread requests across 3 workers
3. queue limits, smarter routing
4. detect dead workers, retry
5. stream tokens, batch requests
6. route to workers that cached the prompt
7. metrics and a real model
8. several gateways at once
