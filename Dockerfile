FROM rust:1.86-bookworm AS build
WORKDIR /src
COPY . .
RUN cargo build --release

FROM debian:bookworm-slim
RUN useradd --create-home --uid 10001 gateway
COPY --from=build /src/target/release/fideslayer-mcp-gateway /usr/local/bin/fideslayer-mcp-gateway
USER gateway
ENV MCP_GATEWAY_BIND=0.0.0.0:8080
EXPOSE 8080
ENTRYPOINT ["/usr/local/bin/fideslayer-mcp-gateway"]
