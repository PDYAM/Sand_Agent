.PHONY: help build run test clean docker-up docker-down docker-logs

help: ## 显示帮助信息
	@echo "Super Agent Gateway - 可用命令:"
	@echo ""
	@grep -E '^[a-zA-Z_-]+:.*?## .*$$' $(MAKEFILE_LIST) | awk 'BEGIN {FS = ":.*?## "}; {printf "  \033[36m%-15s\033[0m %s\n", $$1, $$2}'

build: ## 编译项目
	cargo build --release

run: ## 运行项目
	cargo run

dev: ## 开发模式运行（热重载）
	cargo watch -x run

test: ## 运行测试
	cargo test

check: ## 代码检查
	cargo clippy

fmt: ## 格式化代码
	cargo fmt

clean: ## 清理构建文件
	cargo clean

docker-build: ## 构建Docker镜像
	docker-compose build

docker-up: ## 启动所有服务
	docker-compose up -d

docker-down: ## 停止所有服务
	docker-compose down

docker-logs: ## 查看服务日志
	docker-compose logs -f gateway

docker-ps: ## 查看运行状态
	docker-compose ps

db-migrate: ## 运行数据库迁移
	@echo "TODO: 实现数据库迁移脚本"

seed: ## 填充示例数据
	@echo "TODO: 实现数据填充脚本"

install-tools: ## 安装开发工具
	cargo install cargo-watch
	cargo install cargo-edit
