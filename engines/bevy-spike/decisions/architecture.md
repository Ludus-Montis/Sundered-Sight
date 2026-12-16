```mermaid
flowchart TD
    Q[quantities]
    T[traits]
    C[content]
    S[storage]
    SIM[sim]
    P[perception]
    API[api]
    PLAY[play]

    Q --> C
    T --> C
    Q --> SIM
    T --> SIM
    C --> SIM
    S --> SIM

    SIM --> P
    API --> P
    SIM --> PLAY
    P --> PLAY
    API --> PLAY

    API --> B[Bevy client]
    API --> G[Future frontend]

    SC[scenario definitions] --> APP[Game application]
    PLAY --> APP
    B --> APP
```