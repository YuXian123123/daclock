/**
 * 大时钟 MCP Server
 *
 * 将大时钟的认知智能能力暴露给 Claude Code
 *
 * 核心功能:
 * 1. trinity_decision - 三天才决策
 * 2. godel_check - 哥德尔不完备性检测
 * 3. cognitive_reasoning - 认知推理策略
 * 4. problem_discovery - 问题发现引擎
 */

import { Server } from '@modelcontextprotocol/sdk/server/index.js';
import { StdioServerTransport } from '@modelcontextprotocol/sdk/server/stdio.js';
import {
  CallToolRequestSchema,
  ListToolsRequestSchema,
} from '@modelcontextprotocol/sdk/types.js';

// ============================================================
// 核心数据结构 (从 Rust 移植)
// ============================================================

interface ExecutionGenius {
  name: string;        // 黑塔 | 螺丝咕姆 | 拉蒂奥
  stance: string;      // 创新 | 安全 | 优雅
  score: number;       // 0-1
  weight: number;      // 权重
}

interface ExecutionVerdict {
  geniuses: ExecutionGenius[];
  decision: boolean;
  totalScore: number;
  conflictIntensity: number;
  triangleStability: number;
}

interface GodelWarning {
  type: 'Cycle' | 'Contradiction' | 'Undecidable' | 'SelfReference';
  description: string;
  escapeRoute: string;
  severity: number;
}

// ============================================================
// 三天才决策引擎
// ============================================================

class TrinityGameEngine {
  private weights: [number, number, number] = [0.3, 0.4, 0.3];
  private verdictHistory: ExecutionVerdict[] = [];

  constructor(weights?: [number, number, number]) {
    if (weights) this.weights = weights;
  }

  /**
   * 执行三层博弈决策
   */
  decide(scores: [number, number, number]): ExecutionVerdict {
    const geniuses: ExecutionGenius[] = [
      { name: '黑塔', stance: '创新', score: scores[0], weight: this.weights[0] },
      { name: '螺丝咕姆', stance: '安全', score: scores[1], weight: this.weights[1] },
      { name: '拉蒂奥', stance: '优雅', score: scores[2], weight: this.weights[2] },
    ];

    // 计算加权总分
    const totalScore = scores.reduce((sum, s, i) => sum + s * this.weights[i], 0);

    // 计算冲突强度
    const maxScore = Math.max(...scores);
    const minScore = Math.min(...scores);
    const conflictIntensity = Math.min(maxScore - minScore, 1.0);

    // 计算三角稳定性 (欧拉启发: sin²θ + cos²θ = 1)
    const triangleStability = this.computeTriangleStability(scores);

    const verdict: ExecutionVerdict = {
      geniuses,
      decision: totalScore > 0.5,
      totalScore,
      conflictIntensity,
      triangleStability,
    };

    this.verdictHistory.push(verdict);
    return verdict;
  }

  /**
   * 计算三角稳定性
   */
  private computeTriangleStability(scores: [number, number, number]): number {
    const sum = scores.reduce((a, b) => a + b, 0);
    if (sum === 0) return 1.0;

    const normalized = scores.map(s => s / sum);
    const sumOfSquares = normalized.reduce((a, b) => a + b * b, 0);
    const ideal = 1.0 / 3.0;
    const deviation = Math.abs(sumOfSquares - ideal);

    return 1.0 - Math.min(deviation, 1.0);
  }

  /**
   * 获取历史统计
   */
  getStatistics() {
    const total = this.verdictHistory.length;
    if (total === 0) return null;

    const approved = this.verdictHistory.filter(v => v.decision).length;
    const avgStability = this.verdictHistory.reduce((sum, v) => sum + v.triangleStability, 0) / total;
    const avgConflict = this.verdictHistory.reduce((sum, v) => sum + v.conflictIntensity, 0) / total;

    return {
      totalDecisions: total,
      approvedCount: approved,
      rejectedCount: total - approved,
      avgTriangleStability: avgStability,
      avgConflictIntensity: avgConflict,
    };
  }
}

// ============================================================
// 哥德尔不完备性检测器
// ============================================================

class GodelDetector {
  /**
   * 检测不完备性
   */
  detectIncompleteness(verdicts: ExecutionVerdict[]): GodelWarning | null {
    if (verdicts.length < 3) return null;

    // 检测循环依赖
    const recentCycle = verdicts.slice(-3);
    const hasCycle = recentCycle.every(v => v.conflictIntensity > 0.7);

    // 检测自相矛盾
    const hasContradiction = this.detectContradiction(verdicts);

    // 检测不可判定
    const hasUndecidable = verdicts.slice(-3).some(v =>
      v.totalScore > 0.45 && v.totalScore < 0.55
    );

    // 检测自指悖论
    const hasSelfReference = recentCycle.some(v => v.triangleStability < 0.5);

    if (hasCycle) {
      return {
        type: 'Cycle',
        description: '检测到循环依赖，连续高冲突决策',
        escapeRoute: '引入元认知视角，从更高层级观察决策过程',
        severity: 0.8,
      };
    }

    if (hasContradiction) {
      return {
        type: 'Contradiction',
        description: '检测到自相矛盾，决策方向翻转',
        escapeRoute: '重新审视假设，可能需要引入新约束',
        severity: 0.9,
      };
    }

    if (hasUndecidable) {
      return {
        type: 'Undecidable',
        description: '检测到不可判定状态，决策接近阈值',
        escapeRoute: '提升抽象层级，寻求更一般性的解决方案',
        severity: 0.6,
      };
    }

    if (hasSelfReference) {
      return {
        type: 'SelfReference',
        description: '检测到自指悖论，三角稳定性振荡',
        escapeRoute: '引入新公理，扩展系统边界',
        severity: 0.7,
      };
    }

    return null;
  }

  private detectContradiction(verdicts: ExecutionVerdict[]): boolean {
    if (verdicts.length < 2) return false;
    const recent = verdicts.slice(-2);
    return recent[0].decision !== recent[1].decision &&
           recent[1].conflictIntensity > 0.6;
  }
}

// ============================================================
// 推理策略执行器
// ============================================================

class ReasoningExecutor {
  /**
   * 假设-演绎推理
   */
  hypothesisDeduction(context: {
    knownFacts: string[];
    targetQuestion: string;
  }): { hypothesis: string; predictions: string[]; verificationSteps: string[] } {
    // 生成假设
    const hypothesis = `假设: ${context.targetQuestion} 的答案与已知事实存在关联`;

    // 演绎预测
    const predictions = context.knownFacts.map(f =>
      `若假设成立，则应观察到: ${f} 与目标存在一致性`
    );

    // 验证步骤
    const verificationSteps = [
      '1. 检查假设与已知事实的一致性',
      '2. 寻找支持或反驳假设的证据',
      '3. 根据证据调整置信度',
    ];

    return { hypothesis, predictions, verificationSteps };
  }

  /**
   * 跨域类比推理
   */
  crossDomainAnalogy(context: {
    sourceDomain: string;
    targetDomain: string;
    structuralSimilarity: number;
  }): { mapping: string[]; transferableInsights: string[] } {
    const mapping = [
      `${context.sourceDomain} 的结构可映射到 ${context.targetDomain}`,
      `结构相似度: ${(context.structuralSimilarity * 100).toFixed(1)}%`,
    ];

    const transferableInsights = [
      '可迁移的核心模式',
      '需要调整的领域差异',
      '潜在的创新结合点',
    ];

    return { mapping, transferableInsights };
  }

  /**
   * 反事实推理
   */
  counterfactualReasoning(context: {
    actualSituation: string;
    alternativeCondition: string;
  }): { whatIf: string; consequences: string[]; insights: string[] } {
    const whatIf = `如果 ${context.alternativeCondition} 而不是 ${context.actualSituation}`;

    const consequences = [
      '直接后果: ...',
      '二级效应: ...',
      '长期影响: ...',
    ];

    const insights = [
      '关键可变因素识别',
      '因果链分析',
      '风险评估',
    ];

    return { whatIf, consequences, insights };
  }

  /**
   * 抽象阶梯推理
   */
  abstractionLadder(context: {
    concreteInstances: string[];
    currentAbstraction: number;
  }): { higherAbstraction: string; lowerAbstraction: string[]; patterns: string[] } {
    const higherAbstraction = `提升到抽象层级 ${context.currentAbstraction + 1}`;

    const lowerAbstraction = context.concreteInstances.map(i =>
      `具体化: ${i}`
    );

    const patterns = [
      '识别的共同模式',
      '抽象化的一般规律',
      '可推广的结构特征',
    ];

    return { higherAbstraction, lowerAbstraction, patterns };
  }
}

// ============================================================
// MCP Server 实现
// ============================================================

const engine = new TrinityGameEngine();
const godelDetector = new GodelDetector();
const reasoningExecutor = new ReasoningExecutor();

const server = new Server(
  { name: 'da-clock', version: '1.0.0' },
  {
    capabilities: {
      tools: {},
    },
  }
);

// 列出可用工具
server.setRequestHandler(ListToolsRequestSchema, async () => {
  return {
    tools: [
      {
        name: 'trinity_decision',
        description: '三天才博弈决策 - 黑塔(创新)、螺丝咕姆(安全)、拉蒂奥(优雅) 三维度评估决策',
        inputSchema: {
          type: 'object',
          properties: {
            innovationScore: { type: 'number', description: '创新评分 (0-1)', minimum: 0, maximum: 1 },
            safetyScore: { type: 'number', description: '安全评分 (0-1)', minimum: 0, maximum: 1 },
            eleganceScore: { type: 'number', description: '优雅评分 (0-1)', minimum: 0, maximum: 1 },
            context: { type: 'string', description: '决策上下文描述' },
            weights: {
              type: 'array',
              items: { type: 'number' },
              description: '可选: 自定义权重 [创新, 安全, 优雅]',
              minItems: 3,
              maxItems: 3,
            },
          },
          required: ['innovationScore', 'safetyScore', 'eleganceScore', 'context'],
        },
      },
      {
        name: 'godel_check',
        description: '哥德尔不完备性检测 - 检测循环依赖、自相矛盾、不可判定状态、自指悖论',
        inputSchema: {
          type: 'object',
          properties: {
            decisionHistory: {
              type: 'array',
              description: '最近的决策历史',
              items: {
                type: 'object',
                properties: {
                  decision: { type: 'boolean' },
                  totalScore: { type: 'number' },
                  conflictIntensity: { type: 'number' },
                  triangleStability: { type: 'number' },
                },
              },
            },
          },
          required: ['decisionHistory'],
        },
      },
      {
        name: 'reasoning_strategy',
        description: '执行高级推理策略 - 假设演绎、跨域类比、反事实推理、抽象阶梯',
        inputSchema: {
          type: 'object',
          properties: {
            strategy: {
              type: 'string',
              enum: ['hypothesis-deduction', 'cross-domain-analogy', 'counterfactual', 'abstraction-ladder'],
              description: '推理策略类型',
            },
            context: { type: 'object', description: '策略上下文参数' },
          },
          required: ['strategy', 'context'],
        },
      },
      {
        name: 'get_decision_statistics',
        description: '获取三天才决策的历史统计信息',
        inputSchema: {
          type: 'object',
          properties: {},
        },
      },
    ],
  };
});

// 处理工具调用
server.setRequestHandler(CallToolRequestSchema, async (request) => {
  const { name, arguments: args } = request.params;

  switch (name) {
    case 'trinity_decision': {
      const innovationScore = args.innovationScore as number;
      const safetyScore = args.safetyScore as number;
      const eleganceScore = args.eleganceScore as number;
      const context = args.context as string;

      if (args.weights) {
        const w = args.weights as [number, number, number];
        new TrinityGameEngine(w).decide([innovationScore, safetyScore, eleganceScore]);
      }

      const verdict = engine.decide([innovationScore, safetyScore, eleganceScore]);

      const result = `
## 三天才决策结果

**上下文**: ${context}

### 各天才评分
| 天才 | 立场 | 评分 | 权重 | 贡献 |
|------|------|------|------|------|
| 黑塔 | 创新 | ${innovationScore.toFixed(2)} | ${verdict.geniuses[0].weight.toFixed(2)} | ${(innovationScore * verdict.geniuses[0].weight).toFixed(3)} |
| 螺丝咕姆 | 安全 | ${safetyScore.toFixed(2)} | ${verdict.geniuses[1].weight.toFixed(2)} | ${(safetyScore * verdict.geniuses[1].weight).toFixed(3)} |
| 拉蒂奥 | 优雅 | ${eleganceScore.toFixed(2)} | ${verdict.geniuses[2].weight.toFixed(2)} | ${(eleganceScore * verdict.geniuses[2].weight).toFixed(3)} |

### 决策指标
- **最终决策**: ${verdict.decision ? '✅ 通过' : '❌ 拒绝'}
- **总分**: ${verdict.totalScore.toFixed(3)}
- **冲突强度**: ${verdict.conflictIntensity.toFixed(3)}
- **三角稳定性**: ${verdict.triangleStability.toFixed(3)}

### 解读
${verdict.conflictIntensity > 0.7 ? '⚠️ 高冲突：各天才立场差异较大，建议深入讨论' : '✅ 低冲突：各天才立场一致'}
${verdict.triangleStability < 0.5 ? '⚠️ 稳定性低：决策可能不稳定' : '✅ 稳定性高：决策可靠'}
`;

      return { content: [{ type: 'text', text: result }] };
    }

    case 'godel_check': {
      const history = args.decisionHistory as ExecutionVerdict[];
      const warning = godelDetector.detectIncompleteness(history);

      if (!warning) {
        return {
          content: [{
            type: 'text',
            text: '## 哥德尔检测\n\n✅ 未检测到不完备性问题，系统状态良好。',
          }],
        };
      }

      const result = `
## ⚠️ 哥德尔不完备性警告

**类型**: ${warning.type}
**严重程度**: ${(warning.severity * 100).toFixed(0)}%

### 描述
${warning.description}

### 逃逸路径
${warning.escapeRoute}

### 建议
${warning.type === 'Cycle' ? '考虑引入外部视角或暂停决策进行反思' : ''}
${warning.type === 'Contradiction' ? '检查决策标准是否一致，可能需要重新定义问题' : ''}
${warning.type === 'Undecidable' ? '收集更多信息或提升抽象层级' : ''}
${warning.type === 'SelfReference' ? '扩展系统边界，引入新的约束或公理' : ''}
`;

      return { content: [{ type: 'text', text: result }] };
    }

    case 'reasoning_strategy': {
      const strategy = args.strategy as string;
      const context = args.context as Record<string, unknown>;

      let result: string;

      switch (strategy) {
        case 'hypothesis-deduction': {
          const r = reasoningExecutor.hypothesisDeduction(context as {
            knownFacts: string[];
            targetQuestion: string;
          });
          result = `
## 假设-演绎推理

### 假设
${r.hypothesis}

### 演绎预测
${r.predictions.map(p => `- ${p}`).join('\n')}

### 验证步骤
${r.verificationSteps.map(s => `- ${s}`).join('\n')}
`;
          break;
        }

        case 'cross-domain-analogy': {
          const r = reasoningExecutor.crossDomainAnalogy(context as {
            sourceDomain: string;
            targetDomain: string;
            structuralSimilarity: number;
          });
          result = `
## 跨域类比推理

### 结构映射
${r.mapping.map(m => `- ${m}`).join('\n')}

### 可迁移洞察
${r.transferableInsights.map(i => `- ${i}`).join('\n')}
`;
          break;
        }

        case 'counterfactual': {
          const r = reasoningExecutor.counterfactualReasoning(context as {
            actualSituation: string;
            alternativeCondition: string;
          });
          result = `
## 反事实推理

### 反事实假设
${r.whatIf}

### 可能后果
${r.consequences.map(c => `- ${c}`).join('\n')}

### 洞察
${r.insights.map(i => `- ${i}`).join('\n')}
`;
          break;
        }

        case 'abstraction-ladder': {
          const r = reasoningExecutor.abstractionLadder(context as {
            concreteInstances: string[];
            currentAbstraction: number;
          });
          result = `
## 抽象阶梯推理

### 更高抽象
${r.higherAbstraction}

### 具体化实例
${r.lowerAbstraction.map(l => `- ${l}`).join('\n')}

### 识别的模式
${r.patterns.map(p => `- ${p}`).join('\n')}
`;
          break;
        }

        default:
          result = '未知策略类型';
      }

      return { content: [{ type: 'text', text: result }] };
    }

    case 'get_decision_statistics': {
      const stats = engine.getStatistics();

      if (!stats) {
        return {
          content: [{
            type: 'text',
            text: '## 决策统计\n\n暂无决策历史。',
          }],
        };
      }

      const result = `
## 三天才决策统计

- **总决策数**: ${stats.totalDecisions}
- **通过数**: ${stats.approvedCount}
- **拒绝数**: ${stats.rejectedCount}
- **平均三角稳定性**: ${stats.avgTriangleStability.toFixed(3)}
- **平均冲突强度**: ${stats.avgConflictIntensity.toFixed(3)}
`;

      return { content: [{ type: 'text', text: result }] };
    }

    default:
      throw new Error(`Unknown tool: ${name}`);
  }
});

// 启动服务器
async function main() {
  const transport = new StdioServerTransport();
  await server.connect(transport);
}

main().catch(console.error);
