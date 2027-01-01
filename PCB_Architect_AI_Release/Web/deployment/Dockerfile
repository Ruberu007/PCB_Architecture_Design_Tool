FROM node:24-bookworm-slim AS frontend
WORKDIR /src/frontend
COPY frontend/package*.json ./
RUN npm ci
COPY frontend/ ./
# Relative same-origin API base: dot is a non-empty base and preserves existing transport.
RUN VITE_API_BASE_URL=. VITE_DEMO_MODE=false npm run build
FROM rust:1.96-bookworm AS backend
WORKDIR /src
COPY Cargo.toml Cargo.lock ./
COPY crates ./crates
RUN cargo build --locked --release -p pcb-server
FROM debian:bookworm-slim AS runtime
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates libfontconfig1 libfreetype6 fonts-liberation2 fonts-dejavu-core curl && rm -rf /var/lib/apt/lists/* && useradd -u 10001 -m pcb && mkdir -p /data && chown pcb:pcb /data
COPY --from=backend /src/target/release/pcb-server /usr/local/bin/pcb-server
COPY --from=frontend /src/frontend/dist /srv/frontend
USER pcb
ENV PCB_DATABASE_URL=sqlite:///data/projects.db PCB_PORT=3030
WORKDIR /data
HEALTHCHECK --interval=30s --timeout=3s CMD curl --fail http://127.0.0.1:3030/api/health || exit 1
ENTRYPOINT ["/usr/local/bin/pcb-server"]

COPY LICENSE /usr/local/share/pcb-architect-ai/LICENSE
COPY PCB_Architect_AI_Release/Documentation/Third_Party_Notices /usr/local/share/pcb-architect-ai/Third_Party_Notices
