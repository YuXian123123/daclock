# 知识蒸馏技术

## 渐进式蒸馏
减少推理步数的同时保持质量。

```python
class DistillationTrainer:
    def __init__(self, teacher, student):
        self.teacher = teacher
        self.student = student

    def train_step(self, x_0):
        # 教师多步
        teacher_trajectory = self.teacher.sample(x_0, steps=50)

        # 学生少步
        student_trajectory = self.student.sample(x_0, steps=20)

        # 对齐损失
        loss = self.alignment_loss(
            teacher_trajectory,
            student_trajectory
        )
        return loss

    def alignment_loss(self, teacher_traj, student_traj):
        # 时间步对齐
        teacher_steps = len(teacher_traj)
        student_steps = len(student_traj)

        # 插值对齐
        aligned_teacher = self.interpolate(
            teacher_traj,
            student_steps
        )

        # MSE损失
        return F.mse_loss(student_traj, aligned_teacher)
```

## 一致性模型
```python
class ConsistencyModel(nn.Module):
    """单步生成模型"""
    def forward(self, x_t, t):
        # 直接预测x_0
        return self.net(x_t, t)

    def sample(self, x_T):
        # 只需要一步
        return self.forward(x_T, T)
```
