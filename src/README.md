# 模块说明

## 源码结构

```
src/
├── lib.rs              # FFI 外部声明 + prelude
├── sim.rs              # PilotSim 安全封装
├── builder.rs          # ChipBuilder（自定义芯片配置）
├── peripheral.rs       # Peripheral trait（name/read/write/reset/tick）
├── bridge.rs           # PeripheralBridge（Trait → C vtable 适配器）
├── vtable.rs           # PeripheralVtable（原始 C vtable）
├── error.rs            # FfiError / FfiResult
├── types.rs            # Arch, LoadInfo, SimState
├── dsp32_regs.rs       # DSP32 寄存器 ID 常量
└── dsp2803x_gpio.rs    # GPIO 字地址常量
```

## 核心模块

### sim - PilotSim

模拟器核心模块，提供以下功能：

- **生命周期管理**：创建、销毁模拟器实例
- **固件加载**：加载 TI .out 格式固件
- **执行控制**：单步执行、运行、停止
- **内存访问**：读取/写入内存
- **寄存器访问**：访问 DSP32 寄存器
- **GPIO 操作**：读取/写入 GPIO 引脚
- **时间旅行调试**：`tt_enable()` / `tt_disable()` 启用/禁用，`snapshot()` 创建快照，`back()` / `forward()` 前后导航，`seek()` 跳转到指定状态，`fork()` 分支探索，`checkpoint()` 命名检查点，`history_len()` / `cursor_depth()` 查询历史，`export_history()` 导出 JSON，`gc()` 垃圾回收

### builder - ChipBuilder

用于构建自定义芯片配置：

- 定义内存区域
- 配置外设
- 设置中断映射
- 构建自定义芯片变体

### peripheral - Peripheral Trait

自定义外设必须实现的 Trait：

```rust
pub trait Peripheral {
    fn name(&self) -> &str;
    fn read(&self, offset: u64, size: usize) -> u64;
    fn write(&mut self, offset: u64, size: usize, value: u64);
    fn reset(&mut self);
    fn tick(&mut self);
}
```

### bridge - PeripheralBridge

自动将 Rust Trait 转换为 C vtable 的适配器，用于将自定义外设挂载到模拟器。

### error - 错误处理

```rust
pub enum FfiError {
    NullPointer,
    InvalidArgument,
    OutOfMemory,
    LoadFailed,
    BootFailed,
    StepFailed,
    // ...
}

pub type FfiResult<T> = Result<T, FfiError>;
```

### types - 公共类型

- `Arch`: 架构类型（DSP32, ARM, RISC-V）
- `LoadInfo`: 固件加载信息
- `SimState`: 模拟器状态

### dsp32_regs.rs

DSP32 寄存器 ID 常量，用于直接访问寄存器。

### dsp2803x_gpio.rs

DSP2803x GPIO 寄存器字地址常量，类型化定义便于使用。

## Prelude

导入所有常用类型：

```rust
use dsp2803xx_sim::prelude::*;
```
