# dsp2803xx-sim

[![Rust Version](https://img.shields.io/badge/Rust-1.70+-orange.svg)](https://www.rust-lang.org/)
[![License](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)

## 项目简介

`dsp2803xx-sim` 是 **PilotSim** DSP2803x 芯片模拟器的 Rust SDK 绑定库。本项目提供对 `libpilot_sim.so` 共享库的安全、符合 Rust 惯用风格的接口封装，用于高性能嵌入式系统模拟，支持 TI C2000 DSP、ARM Cortex-M 和 RISC-V 架构。

### 解决的问题

- **固件测试**：无需真实硬件即可加载和调试 TI C2000 DSP2803x 固件
- **外围设备仿真**：通过 Rust `Peripheral` trait 实现自定义外设模型
- **CI/CD 集成**：在持续集成环境中自动化测试嵌入式固件
- **快速原型**：在硬件开发早期阶段进行软件验证

### 适用场景

- 嵌入式固件开发与调试
- 自动化测试与回归测试
- 外设驱动开发
- 教学与培训
- 硬件/软件协同仿真

---

## 核心功能

| 功能 | 描述 |
|------|------|
| **PilotSim 核心** | 创建、加载固件、单步执行、查询模拟器状态 |
| **ChipBuilder** | 构建自定义芯片配置，定义内存映射 |
| **Peripheral Trait** | 在纯 Rust 中实现自定义外设并通过 MMIO 挂载 |
| **PeripheralBridge** | 自动将 Rust Trait 转换为 C FFI vtable |
| **寄存器与 GPIO 辅助** | DSP32 寄存器和 DSP2803x GPIO 地址的类型化常量 |
| **REPL 配置文件** | 通过 `.repl` 文件一次性定义芯片完整内存映射与外设布局 |
| **时间旅行调试** | 快照、回退、前进、分支、检查点，支持完整的执行历史导航 |
| **零拷贝 FFI** | 薄安全封装，无运行时开销 |

---

## 技术栈与依赖

### 运行时依赖

- **平台**：Linux x86_64
- **模拟器引擎**：`libpilot_sim.so`（预编译共享库）

### 开发依赖

- **Rust**：1.70 或更高版本
- **Cargo**：Rust 包管理器
- **C 编译器**（可选）：用于 C FFI 示例

### 依赖关系

```
dsp2803xx-sim (核心 SDK)
    └── libpilot_sim.so (预编译引擎)
```

---

## 快速开始

### 安装

```bash
# 克隆项目
git clone https://github.com/Tachyon-sim/DSP2803xx_Sim.git
cd DSP2803xx_Sim

# 构建项目
cargo build
```

### 配置

确保 `lib/libpilot_sim.so` 在运行时可访问。建议设置环境变量：

```bash
export LD_LIBRARY_PATH=/path/to/dsp2803xx-sim/DSP2803xx_Sim/lib:$LD_LIBRARY_PATH
```

### 基本使用

```rust
use dsp2803xx_sim::prelude::*;

fn main() -> Result<(), FfiError> {
    // 1. 创建 DSP2803x 模拟器
    let mut sim = PilotSim::new_dsp2803x()?;
    println!("[INFO] 模拟器创建成功");

    // 2. 加载固件 (.out 文件)
    let info = sim.load_firmware("firmware.out")?;
    sim.boot(&info)?;

    // 3. 单步执行指定周期数
    sim.step(10000)?;

    // 4. 读取 GPIO 寄存器
    let gpio = sim.gpio_read(dsp2803x_gpio::GPADAT)?;
    println!("GPIO = 0x{:04X}", gpio);

    Ok(())
}
```

---

## 目录结构

```
DSP2803xx_Sim/
├── Cargo.toml              # 项目配置
├── README.md               # 本文档
├── build.rs                # 构建脚本
├── src/                    # 源码模块（详见 src/README.md）
├── repl/                   # REPL 平台配置（详见 repl/README.md）
├── lib/                    # 预编译模拟器引擎
└── include/                # C FFI 头文件
```

---

## 模块说明

| 模块 | 关键类型 | 描述 |
|------|---------|------|
| `sim` | `PilotSim` | 模拟器生命周期、执行、内存、GPIO、寄存器访问、时间旅行调试 |
| `builder` | `ChipBuilder` | 自定义芯片与用户定义内存区域 |
| `peripheral` | `Peripheral` | 自定义外设实现的 Trait |
| `bridge` | `PeripheralBridge` | 自动 Rust Trait → C vtable 转换 |
| `error` | `FfiError`, `FfiResult` | 错误处理 |
| `types` | `Arch`, `LoadInfo`, `SimState` | 公共枚举与结构体 |

详见 [src/README.md](src/README.md)

---

## 使用示例

### 示例 1：基本仿真流程

```rust
use dsp2803xx_sim::prelude::*;

fn basic_simulation() -> Result<(), FfiError> {
    let mut sim = PilotSim::new_dsp2803x()?;
    let info = sim.load_firmware("firmware.out")?;
    sim.boot(&info)?;
    sim.step(10000)?;
    Ok(())
}
```

### 示例 2：从 REPL 配置文件创建

详见 [repl/README.md](repl/README.md)

```rust
use dsp2803xx_sim::prelude::*;

fn from_repl_config() -> Result<(), FfiError> {
    let mut sim = PilotSim::from_repl("repl/dsp2803x.repl")?;
    let info = sim.load_firmware("firmware.out")?;
    sim.boot(&info)?;
    sim.step(10000)?;
    Ok(())
}
```

### 示例 3：时间旅行调试

```rust
use dsp2803xx_sim::prelude::*;

fn time_travel_debug() -> Result<(), FfiError> {
    let mut sim = PilotSim::from_repl("repl/dsp2803x.repl")?;
    let info = sim.load_firmware("firmware.out")?;
    sim.boot(&info)?;

    // 启用时间旅行调试
    sim.tt_enable()?;

    // 执行并创建快照
    sim.step(1000)?;
    let snap = sim.snapshot()?;
    let pc_before = sim.reg_read(dsp32_regs::PC)?;

    // 继续执行
    sim.step(5000)?;

    // 回退到快照
    sim.seek(snap)?;
    let pc_after = sim.reg_read(dsp32_regs::PC)?;
    assert_eq!(pc_before, pc_after); // 状态已恢复

    // 创建命名检查点与分支
    sim.checkpoint("before_critical")?;
    let _fork_id = sim.fork()?; // 探索替代执行路径

    // 查看历史信息
    println!("历史状态数: {}", sim.history_len());
    println!("游标深度: {}", sim.cursor_depth());

    sim.tt_disable()?;
    Ok(())
}
```

### 示例 4：自定义外设

```rust
use dsp2803xx_sim::prelude::*;

struct MyLed {
    state: bool,
}

impl Peripheral for MyLed {
    fn name(&self) -> &str { "led" }
    fn read(&self, _offset: u64, _size: usize) -> u64 { self.state as u64 }
    fn write(&mut self, _offset: u64, _size: usize, value: u64) {
        self.state = value != 0;
    }
}

fn attach_custom_peripheral() -> Result<(), FfiError> {
    let mut sim = PilotSim::new_dsp2803x()?;
    sim.attach_rust_peripheral("led", 0xA000, 0x10, MyLed { state: false })?;
    Ok(())
}
```

---

## 常见问题

**Q: 模拟器支持哪些芯片型号？**

A: 当前支持 `dsp2803x` 和 `dsp28035`。可通过 `PilotSim::new_dsp2803x()`、`PilotSim::new_dsp28035()` 或 `PilotSim::from_repl("xxx.repl")` 创建实例。

**Q: 如何调试固件加载问题？**

A: 使用 `sim.load_firmware()` 后检查返回的 `LoadInfo`，确认入口点、栈基地址和栈大小是否正确。

**Q: 自定义外设的地址空间如何确定？**

A: 参考 DSP2803x 数据手册的内存映射，确保自定义外设地址不与内置外设冲突。

**Q: 运行时找不到 `libpilot_sim.so` 怎么办？**

A: 设置 `LD_LIBRARY_PATH` 环境变量指向包含该库的目录，或将库复制到系统库路径。

**Q: 时间旅行调试会影响性能吗？**

A: 启用时间旅行后，每次快照会保存完整 CPU 和内存状态，有一定的内存开销。可通过 `gc()` 手动回收不再需要的历史状态。不使用时通过 `tt_disable()` 关闭即可恢复正常性能。

---

## 相关项目

- [`dsp2803xx-sim-peripherals`](https://github.com/Tachyon-sim/DSP2803xx_Sim_Peripherals) — 13 个即用型外设模型
- [`dsp2803xx-sim-examples`](https://github.com/Tachyon-sim/DSP2803xx_Sim_Examples) — 使用示例与 C 语言演示

---

## 许可证

本项目采用 MIT 许可证。详见 [LICENSE](LICENSE) 文件。

---

## 贡献指南

欢迎贡献代码！请遵循以下步骤：

1. Fork 本仓库
2. 创建功能分支 (`git checkout -b feature/amazing-feature`)
3. 提交更改 (`git commit -m 'Add some amazing feature'`)
4. 推送到分支 (`git push origin feature/amazing-feature`)
5. 创建 Pull Request

---

## 联系方式

- 项目主页：[Tachyon-sim](https://github.com/Tachyon-sim)
- 项目维护者：XYL
- 邮箱：mail@pilot-sim.cn
- 问题反馈：[GitHub Issues](https://github.com/Tachyon-sim/DSP2803xx_Sim/issues)
