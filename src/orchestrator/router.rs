use tracing::info;

/// 定义模型级别 (可用资源池)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModelTier {
    /// 本地极速小模型 (如 Qwen1.5-7B, Llama3-8B)
    /// 用于处理低复杂度、高频任务，成本极低、延迟极低
    LocalSlm,
    
    /// 云端高能大模型 (如 GPT-4o, Claude 3.5 Sonnet, Qwen-Max)
    /// 用于处理复杂推理、代码生成、长文分析，成本较高
    CloudLlm,
}

/// 智能模型路由中枢
pub struct ModelRouter {
    /// 复杂度阈值 (0.0 ~ 1.0)
    /// 当请求评分高于或等于此阈值时，路由至 CloudLlm
    complexity_threshold: f32,
}

impl ModelRouter {
    pub fn new(threshold: f32) -> Self {
        Self {
            complexity_threshold: threshold,
        }
    }

    /// 启发式打分系统：评估请求的复杂度 (0.0 ~ 1.0)
    /// * 未来可接入本地微型分类器如 HuggingFace Candle 运行の二分类模型。
    /// * 当前原型使用规则与关键词启发式打分。
    pub fn evaluate_complexity(&self, prompt: &str) -> f32 {
        let text = prompt.trim();
        let len = text.chars().count();
        
        // 1. 极速规则：如果非常短，通常是闲聊或基础指令
        if len < 20 {
            return 0.1;
        }

        let mut score = 0.0_f32;

        // 2. 长度因子 (越长分越高，最多贡献 0.4 分)
        if len > 500 {
            score += 0.4;
        } else if len > 200 {
            score += 0.2;
        } else if len > 50 {
            score += 0.1;
        }

        // 3. 关键词频因子 (代表复杂度的关键词，如代码、分析逻辑)
        let complex_keywords = ["分析", "代码", "框架", "架构", "设计", "数据库", "SQL", "报错", "正则", "优化", "重构"];
        let mut keyword_hits = 0;
        for kw in complex_keywords {
            if text.contains(kw) {
                keyword_hits += 1;
            }
        }
        
        // 每个复杂关键词贡献 0.15 分，最多贡献 0.45 分
        score += (keyword_hits as f32 * 0.15).min(0.45);

        // 4. 特殊格式要求 (JSON 结构化提取、多步规划等，往往需要更强的遵循指令能力)
        if text.contains("JSON") || text.contains("XML") || text.contains("Markdown") || text.contains("步骤") {
             score += 0.15;
        }

        // 归一化限制在 1.0
        score.min(1.0)
    }

    /// 执行路由决策
    pub fn route_request(&self, prompt: &str) -> ModelTier {
        let complexity_score = self.evaluate_complexity(prompt);
        
        if complexity_score >= self.complexity_threshold {
            info!("↗️ 路由决策: 评分 {:.2} >= 阈值 {:.2} -> 路由至 [云端高能模型 (CloudLlm)]", complexity_score, self.complexity_threshold);
            ModelTier::CloudLlm
        } else {
            info!("↘️ 路由决策: 评分 {:.2} < 阈值 {:.2} -> 路由至 [本地极速模型 (LocalSlm)]", complexity_score, self.complexity_threshold);
            ModelTier::LocalSlm
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_evaluate_complexity_simple() {
        let router = ModelRouter::new(0.6);
        let score = router.evaluate_complexity("你好，请问今天天气怎么样？");
        assert!(score < 0.3, "闲聊句子应该得分较低");
        assert_eq!(router.route_request("你好"), ModelTier::LocalSlm);
    }

    #[test]
    fn test_evaluate_complexity_medium() {
        let router = ModelRouter::new(0.6);
        let score = router.evaluate_complexity("请帮我写一段总结，关于昨天的会议记录。");
        assert!(score >= 0.1 && score < 0.6, "中等长度的文本应该被准确分类");
    }

    #[test]
    fn test_evaluate_complexity_high() {
        let router = ModelRouter::new(0.6);
        // 包含 "代码", "架构", 等关键词，而且长度较长
        let prompt = "请分析这段代码的底层架构，指出可能存在的内存泄漏问题，并帮我进行重构，最后输出修改后的 Markdown 和 JSON 结构对比。代码如下：...";
        let score = router.evaluate_complexity(prompt);
        assert!(score > 0.6, "复杂的代码重构请求得分必须高");
        assert_eq!(router.route_request(prompt), ModelTier::CloudLlm);
    }
}
