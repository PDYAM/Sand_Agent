# Multi-stage Dockerfile for Super Agent Gateway

# ============================================
# Stage 1: Build
# ============================================
FROM rust:1.75-alpine AS builder

# 安装构建依赖
RUN apk add --no-cache \
    musl-dev \
    pkgconfig \
    openssl-dev \
    postgresql-dev \
    build-base

WORKDIR /app

# 复制Cargo配置
COPY Cargo.toml Cargo.lock ./

# 创建虚拟源码目录以利用Docker缓存
RUN mkdir src && \
    echo "fn main() {}" > src/main.rs && \
    cargo build --release && \
    rm -rf src

# 复制实际源码
COPY src ./src

# 构建项目
RUN cargo build --release

# ============================================
# Stage 2: Runtime
# ============================================
FROM alpine:3.19

# 安装运行时依赖
RUN apk add --no-cache \
    ca-certificates \
    openssl \
    postgresql-client

# 创建非root用户
RUN addgroup -S appgroup && \
    adduser -S appuser -G appgroup

WORKDIR /app

# 从构建阶段复制二进制文件
COPY --from=builder /app/target/release/super_agent_gateway /app/super_agent_gateway

# 修改所有权
RUN chown -R appuser:appgroup /app

# 切换到非root用户
USER appuser

# 暴露端口
EXPOSE 3000

# 健康检查
HEALTHCHECK --interval=30s --timeout=10s --start-period=5s --retries=3 \
    CMD wget --no-verbose --tries=1 --spider http://localhost:3000/health || exit 1

# 启动应用
CMD ["./super_agent_gateway"]
