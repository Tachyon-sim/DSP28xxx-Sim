# libpilot_sim.so — API 参考手册

PilotSim 芯片模拟器引擎的预编译共享库。支持 TI C2000 DSP、ARM Cortex-M 和 RISC-V 架构的高性能指令级仿真。

本文档覆盖 `libpilot_sim.so` 导出的全部 C API，以及 `dsp2803xx-sim` crate 提供的对应 Rust 安全封装。

- **C 头文件**：[`../include/pilot_sim.h`](../include/pilot_sim.h)
- **Rust 封装**：[`../src/sim.rs`](../src/sim.rs)（`PilotSim` 结构体）

---

## 约定

**错误处理**：
- 返回 `int` 的函数：`0` = 成功，`< 0` = 失败
- 返回指针的函数：`NULL` = 失败
- 出错后调用 `pilot_sim_get_last_error()` 获取线程局部的错误消息

**地址约定**：
- DSP 架构使用**字地址**（16-bit word），引擎内部自动转换为字节地址（`byte_addr = word_addr × 2`）
- ARM / RISC-V 使用标准**字节地址**

**线程安全**：一个 handle 限在一个线程中使用，不同 handle 可并发操作。

---

## 目录

1. [错误查询](#1-错误查询)
2. [创建与销毁](#2-创建与销毁)
3. [固件加载](#3-固件加载)
4. [启动引导](#4-启动引导)
5. [执行控制](#5-执行控制)
6. [内存操作](#6-内存操作)
7. [寄存器操作](#7-寄存器操作)
8. [GPIO 操作](#8-gpio-操作)
9. [外设挂载](#9-外设挂载)
10. [状态查询](#10-状态查询)
11. [ChipBuilder](#11-chipbuilder)
12. [时间旅行调试](#12-时间旅行调试)
13. [寄存器 ID 常量](#13-寄存器-id-常量)
14. [GPIO 地址常量](#14-gpio-地址常量)

---

## 1. 错误查询

### `pilot_sim_get_last_error`

获取最近一次错误的描述字符串（线程局部）。

```c
const char *pilot_sim_get_last_error(void);
```

- **返回**：NUL 结尾的错误消息，无错误时返回 `NULL`。指针在下次出错调用前有效。

**Rust**：`PilotSim::last_error() -> String`

---

## 2. 创建与销毁

### `pilot_sim_create_dsp2803x`

创建 TMS320F2803x 模拟器实例（含完整默认内存映射和内置外设）。

```c
PilotSimHandle *pilot_sim_create_dsp2803x(void);
```

- **返回**：模拟器 handle，失败返回 `NULL`。

**Rust**：`PilotSim::new_dsp2803x() -> FfiResult<PilotSim>`

### `pilot_sim_create_dsp28035`

创建 TMS320F28035 模拟器实例。

```c
PilotSimHandle *pilot_sim_create_dsp28035(void);
```

**Rust**：`PilotSim::new_dsp28035() -> FfiResult<PilotSim>`

### `pilot_sim_create_from_repl`

从 `.repl` 平台描述文件创建模拟器，一个文件定义完整的内存映射和外设布局。

```c
PilotSimHandle *pilot_sim_create_from_repl(const char *repl_path);
```

- **repl_path**：`.repl` 文件路径（UTF-8）。
- **返回**：模拟器 handle，失败返回 `NULL`。

**Rust**：`PilotSim::from_repl(repl_path: &str) -> FfiResult<PilotSim>`

### `pilot_sim_destroy`

销毁模拟器实例并释放所有资源。传 `NULL` 为空操作。

```c
void pilot_sim_destroy(PilotSimHandle *handle);
```

**Rust**：自动在 `Drop` 中调用，无需手动调用。

---

## 3. 固件加载

### `pilot_sim_load_firmware`

从文件加载固件（支持 ELF 和 TI COFF 格式）。

```c
LoadInfoHandle *pilot_sim_load_firmware(PilotSimHandle *handle,
                                        const char *firmware_path);
```

- **firmware_path**：固件文件路径（UTF-8）。
- **返回**：`LoadInfoHandle`，失败返回 `NULL`。用完后需调用 `pilot_sim_destroy_load_info()` 释放。

**Rust**：`sim.load_firmware(path: &str) -> FfiResult<LoadInfo>`（`LoadInfo` 自动 Drop）

### `pilot_sim_destroy_load_info`

释放 `LoadInfoHandle`。传 `NULL` 为空操作。

```c
void pilot_sim_destroy_load_info(LoadInfoHandle *handle);
```

### `pilot_sim_load_info_entry_point`

获取固件入口点（字节地址）。

```c
uint64_t pilot_sim_load_info_entry_point(LoadInfoHandle *handle);
```

### `pilot_sim_load_info_stack_base`

获取栈基地址（DSP 为字地址）。

```c
uint64_t pilot_sim_load_info_stack_base(LoadInfoHandle *handle);
```

### `pilot_sim_load_info_stack_size`

获取栈大小（字节）。

```c
size_t pilot_sim_load_info_stack_size(LoadInfoHandle *handle);
```

---

## 4. 启动引导

### `pilot_sim_boot`

使用已加载的固件信息引导模拟器。设置入口点、栈指针等 CPU 初始状态。

```c
int pilot_sim_boot(PilotSimHandle *handle, LoadInfoHandle *load_info);
```

**Rust**：`sim.boot(&load_info) -> FfiResult<()>`

---

## 5. 执行控制

### `pilot_sim_step`

单步执行指定数量的指令。

```c
int pilot_sim_step(PilotSimHandle *handle, uint64_t count);
```

- **count**：要执行的指令数。

**Rust**：`sim.step(count: u64) -> FfiResult<()>`

### `pilot_sim_start`

启动连续执行。

```c
int pilot_sim_start(PilotSimHandle *handle, uint64_t timeout_us);
```

- **timeout_us**：超时时间（微秒），`0` 表示无超时。

**Rust**：`sim.start(timeout_us: u64) -> FfiResult<()>`

### `pilot_sim_start_at`

从指定字节地址开始执行。

```c
int pilot_sim_start_at(PilotSimHandle *handle,
                       uint64_t start_addr, uint64_t timeout_us);
```

**Rust**：`sim.start_at(start_addr: u64, timeout_us: u64) -> FfiResult<()>`

### `pilot_sim_run_until`

执行直到到达指定字节地址。

```c
int pilot_sim_run_until(PilotSimHandle *handle,
                        uint64_t until_addr, uint64_t timeout_us);
```

**Rust**：`sim.run_until(until_addr: u64, timeout_us: u64) -> FfiResult<()>`

### `pilot_sim_stop`

停止当前执行。

```c
int pilot_sim_stop(PilotSimHandle *handle);
```

**Rust**：`sim.stop() -> FfiResult<()>`

### `pilot_sim_reset`

复位模拟器至初始状态。

```c
int pilot_sim_reset(PilotSimHandle *handle);
```

**Rust**：`sim.reset() -> FfiResult<()>`

---

## 6. 内存操作

### `pilot_sim_mem_read`

从指定地址读取内存。

```c
int pilot_sim_mem_read(PilotSimHandle *handle,
                       uint64_t addr, uint8_t *buf, size_t len);
```

- **addr**：起始地址。
- **buf**：接收缓冲区。
- **len**：读取字节数。

**Rust**：`sim.mem_read(addr: u64, buf: &mut [u8]) -> FfiResult<()>`

Rust 辅助方法：
- `sim.mem_read_u16(addr) -> FfiResult<u16>` — 读取 16 位值
- `sim.mem_read_u32(addr) -> FfiResult<u32>` — 读取 32 位值

### `pilot_sim_mem_write`

向指定地址写入内存。

```c
int pilot_sim_mem_write(PilotSimHandle *handle,
                        uint64_t addr, const uint8_t *data, size_t len);
```

**Rust**：`sim.mem_write(addr: u64, data: &[u8]) -> FfiResult<()>`

Rust 辅助方法：
- `sim.mem_write_u16(addr, value) -> FfiResult<()>`
- `sim.mem_write_u32(addr, value) -> FfiResult<()>`

### `pilot_sim_add_memory`

运行时动态添加内存区域。

```c
int pilot_sim_add_memory(PilotSimHandle *handle, uint64_t base, size_t size);
```

- **base**：内存区域基地址。
- **size**：内存大小（字节）。

---

## 7. 寄存器操作

### `pilot_sim_reg_read`

读取指定寄存器的值。

```c
int pilot_sim_reg_read(PilotSimHandle *handle, int reg, uint64_t *value);
```

- **reg**：寄存器 ID（参见 [寄存器 ID 常量](#13-寄存器-id-常量)）。
- **value**：输出参数，接收寄存器值。

**Rust**：`sim.reg_read(reg: i32) -> FfiResult<u64>`

### `pilot_sim_reg_write`

写入指定寄存器。

```c
int pilot_sim_reg_write(PilotSimHandle *handle, int reg, uint64_t value);
```

**Rust**：`sim.reg_write(reg: i32, value: u64) -> FfiResult<()>`

---

## 8. GPIO 操作

所有 GPIO 函数使用**字地址**（参见 [GPIO 地址常量](#14-gpio-地址常量)）。

### `pilot_sim_gpio_read`

读取 16 位 GPIO 端口值。

```c
int pilot_sim_gpio_read(PilotSimHandle *handle,
                        uint64_t gpio_addr, uint16_t *value);
```

**Rust**：`sim.gpio_read(gpio_addr: u64) -> FfiResult<u16>`

### `pilot_sim_gpio_write`

写入 16 位 GPIO 端口值。

```c
int pilot_sim_gpio_write(PilotSimHandle *handle,
                         uint64_t gpio_addr, uint16_t value);
```

**Rust**：`sim.gpio_write(gpio_addr: u64, value: u16) -> FfiResult<()>`

### `pilot_sim_gpio_toggle`

翻转 16 位 GPIO 端口全部引脚。

```c
int pilot_sim_gpio_toggle(PilotSimHandle *handle, uint64_t gpio_addr);
```

**Rust**：`sim.gpio_toggle(gpio_addr: u64) -> FfiResult<()>`

---

## 9. 外设挂载

### `pilot_sim_attach_peripheral`

将自定义外设挂载到模拟器的 MMIO 地址空间。

```c
int pilot_sim_attach_peripheral(PilotSimHandle *handle,
                                const char *name,
                                uint64_t base_addr,
                                size_t size,
                                void *user_ctx,
                                const PilotSimPeripheralVtable *vtable);
```

- **name**：外设名称（UTF-8，用于调试和日志）。
- **base_addr**：MMIO 基地址（DSP 为字地址，其他为字节地址）。
- **size**：寄存器空间大小（字节）。
- **user_ctx**：透传给所有 vtable 回调的不透明指针，库不管理其生命周期。
- **vtable**：函数指针表（库会复制一份，调用者可在调用后释放）。

**PilotSimPeripheralVtable 结构**：

```c
typedef struct PilotSimPeripheralVtable {
    uint64_t (*read)(void *ctx, uint64_t offset, size_t size);   // 必须
    void (*write)(void *ctx, uint64_t offset, size_t size, uint64_t value); // 必须
    void (*reset)(void *ctx);           // 可选，NULL 表示无操作
    void (*tick)(void *ctx, uint64_t cycles); // 可选，NULL 表示无操作
} PilotSimPeripheralVtable;
```

**Rust**：`sim.attach_rust_peripheral(name, base_addr, size, impl Peripheral) -> FfiResult<()>`

> ⚠️ 当前版本 `libpilot_sim.so` 尚未导出此符号，Rust 端调用会返回错误。

---

## 10. 状态查询

### `pilot_sim_get_state`

获取模拟器当前状态。

```c
int pilot_sim_get_state(PilotSimHandle *handle);
```

返回值为以下常量之一：

| 常量 | 值 | 含义 |
|------|----|------|
| `PILOT_SIM_STATE_UNINITIALIZED` | 0 | 未初始化 |
| `PILOT_SIM_STATE_READY` | 1 | 就绪（已初始化） |
| `PILOT_SIM_STATE_RUNNING` | 2 | 执行中 |
| `PILOT_SIM_STATE_STOPPED` | 3 | 已停止/暂停 |
| `PILOT_SIM_STATE_ERROR` | 4 | 错误状态 |

**Rust**：`sim.state() -> SimState`

### `pilot_sim_get_arch`

获取模拟器架构。

```c
int pilot_sim_get_arch(PilotSimHandle *handle);
```

返回值为以下常量之一：

| 常量 | 值 | 架构 |
|------|----|------|
| `PILOT_SIM_ARCH_DSP32` | 0 | TI C2000 DSP |
| `PILOT_SIM_ARCH_ARM` | 1 | ARM Cortex-M |
| `PILOT_SIM_ARCH_ARM64` | 2 | AArch64 |
| `PILOT_SIM_ARCH_RISCV32` | 3 | RISC-V 32 位 |
| `PILOT_SIM_ARCH_RISCV64` | 4 | RISC-V 64 位 |

### `pilot_sim_version`

获取库版本字符串。

```c
const char *pilot_sim_version(void);
```

- **返回**：静态生命周期的版本字符串，永不为 `NULL`。

**Rust**：`PilotSim::version() -> String`

---

## 11. ChipBuilder

用于构建自定义芯片配置的 Builder API。

> ⚠️ 当前版本 `libpilot_sim.so` 尚未导出 `pilot_sim_builder_*` 系列符号。

### `pilot_sim_builder_new`

创建新的 ChipBuilder。

```c
BuilderHandle *pilot_sim_builder_new(int arch_id);
```

- **arch_id**：`PILOT_SIM_ARCH_*` 常量之一。

**Rust**：`ChipBuilder::new(arch: Arch) -> FfiResult<ChipBuilder>`

### `pilot_sim_builder_add_memory`

向 Builder 添加内存区域。

```c
int pilot_sim_builder_add_memory(BuilderHandle *builder,
                                 uint64_t base, size_t size,
                                 const char *name);
```

- **name**：区域名称（UTF-8），可为 `NULL`。

### `pilot_sim_builder_attach_peripheral`

向 Builder 挂载外设。语义同 `pilot_sim_attach_peripheral`。

```c
int pilot_sim_builder_attach_peripheral(BuilderHandle *builder,
                                        const char *name,
                                        uint64_t base_addr,
                                        size_t size,
                                        void *user_ctx,
                                        const PilotSimPeripheralVtable *vtable);
```

### `pilot_sim_builder_build`

消费 Builder 并生成模拟器实例。调用后 Builder 自动销毁，**不要**再调用 `pilot_sim_builder_destroy`。

```c
PilotSimHandle *pilot_sim_builder_build(BuilderHandle *builder);
```

### `pilot_sim_builder_destroy`

销毁 Builder（取消构建时使用）。传 `NULL` 为空操作。

```c
void pilot_sim_builder_destroy(BuilderHandle *builder);
```

---

## 12. 时间旅行调试

时间旅行调试允许在执行过程中保存状态快照，随后回退、前进、跳转到任意快照，或从某个状态分支出新的执行路径。

### 典型工作流

```
tt_enable → step → snapshot → step → back → seek → fork → ... → tt_disable
```

### `pilot_sim_tt_enable`

启用时间旅行调试功能。

```c
int pilot_sim_tt_enable(PilotSimHandle *handle);
```

**Rust**：`sim.tt_enable() -> FfiResult<()>`

### `pilot_sim_tt_disable`

禁用时间旅行调试并清除所有历史状态。

```c
int pilot_sim_tt_disable(PilotSimHandle *handle);
```

**Rust**：`sim.tt_disable() -> FfiResult<()>`

### `pilot_sim_tt_is_enabled`

查询时间旅行调试是否已启用。

```c
int pilot_sim_tt_is_enabled(PilotSimHandle *handle);
```

- **返回**：`1` = 已启用，`0` = 未启用，`-1` = 无效 handle。

**Rust**：`sim.tt_is_enabled() -> bool`

### `pilot_sim_snapshot`

创建当前状态的快照。

```c
int pilot_sim_snapshot(PilotSimHandle *handle, uint64_t *out_state_id);
```

- **out_state_id**：输出参数，接收快照的 State ID（用于 `seek`/`back` 等操作）。

**Rust**：`sim.snapshot() -> FfiResult<u64>`

### `pilot_sim_back`

在执行历史中回退 N 步。

```c
int pilot_sim_back(PilotSimHandle *handle, size_t steps, size_t *out_actual);
```

- **steps**：请求回退的步数。
- **out_actual**：输出参数，接收实际回退步数（到达历史起点时可能小于请求值）。可为 `NULL`。

**Rust**：`sim.back(steps: usize) -> FfiResult<usize>`

### `pilot_sim_forward`

在执行历史中前进一步。

```c
int pilot_sim_forward(PilotSimHandle *handle);
```

**Rust**：`sim.forward() -> FfiResult<()>`

### `pilot_sim_seek`

跳转到指定 State ID 对应的状态。

```c
int pilot_sim_seek(PilotSimHandle *handle, uint64_t state_id);
```

- **state_id**：由 `snapshot`、`fork` 或 `checkpoint` 返回的 ID。

**Rust**：`sim.seek(state_id: u64) -> FfiResult<()>`

### `pilot_sim_fork`

从当前状态创建分支点，用于探索替代执行路径。

```c
int pilot_sim_fork(PilotSimHandle *handle, uint64_t *out_state_id);
```

- **out_state_id**：输出参数，接收分支的 State ID。

**Rust**：`sim.fork() -> FfiResult<u64>`

### `pilot_sim_checkpoint`

创建命名检查点（带标签的快照）。

```c
int pilot_sim_checkpoint(PilotSimHandle *handle,
                         const char *label, uint64_t *out_state_id);
```

- **label**：检查点标签（UTF-8）。
- **out_state_id**：输出参数，接收检查点的 State ID。

**Rust**：`sim.checkpoint(label: &str) -> FfiResult<u64>`

### `pilot_sim_history_len`

获取历史中的状态总数。

```c
int64_t pilot_sim_history_len(PilotSimHandle *handle);
```

- **返回**：`>= 0` = 状态数，`-1` = 无效 handle。

**Rust**：`sim.history_len() -> usize`

### `pilot_sim_cursor_depth`

获取当前游标在历史中的深度。

```c
int64_t pilot_sim_cursor_depth(PilotSimHandle *handle);
```

- **返回**：`>= 0` = 深度，`-1` = 无效 handle。

**Rust**：`sim.cursor_depth() -> usize`

### `pilot_sim_export_history`

将完整执行历史导出为 JSON 字符串。

```c
char *pilot_sim_export_history(PilotSimHandle *handle);
```

- **返回**：新分配的 C 字符串，调用者**必须**通过 `pilot_sim_free_string()` 释放；不可用时返回 `NULL`。

**Rust**：`sim.export_history() -> Option<String>`（自动管理内存）

### `pilot_sim_free_string`

释放由 `pilot_sim_export_history()` 返回的字符串。传 `NULL` 为空操作。

```c
void pilot_sim_free_string(char *ptr);
```

### `pilot_sim_tt_gc`

对时间旅行状态历史执行垃圾回收，释放不可达的状态。

```c
int pilot_sim_tt_gc(PilotSimHandle *handle, size_t *out_freed);
```

- **out_freed**：输出参数，接收释放的状态数。可为 `NULL`。

**Rust**：`sim.gc() -> FfiResult<usize>`

---

## 13. 寄存器 ID 常量

用于 `pilot_sim_reg_read` / `pilot_sim_reg_write` 的 DSP32 (TI C28x) 寄存器 ID。

| C 宏 | Rust 常量 | 值 | 寄存器 | 说明 |
|------|-----------|---:|--------|------|
| `PILOT_SIM_REG_ACC` | `dsp32_regs::ACC` | 0 | ACC | 32 位累加器 |
| `PILOT_SIM_REG_AH` | `dsp32_regs::AH` | 1 | AH | ACC 高 16 位 |
| `PILOT_SIM_REG_AL` | `dsp32_regs::AL` | 2 | AL | ACC 低 16 位 |
| `PILOT_SIM_REG_XAR0` | `dsp32_regs::XAR0` | 3 | XAR0 | 辅助寄存器 0 |
| `PILOT_SIM_REG_XAR1` | `dsp32_regs::XAR1` | 4 | XAR1 | 辅助寄存器 1 |
| `PILOT_SIM_REG_XAR2` | `dsp32_regs::XAR2` | 5 | XAR2 | 辅助寄存器 2 |
| `PILOT_SIM_REG_XAR3` | `dsp32_regs::XAR3` | 6 | XAR3 | 辅助寄存器 3 |
| `PILOT_SIM_REG_XAR4` | `dsp32_regs::XAR4` | 7 | XAR4 | 辅助寄存器 4 |
| `PILOT_SIM_REG_XAR5` | `dsp32_regs::XAR5` | 8 | XAR5 | 辅助寄存器 5 |
| `PILOT_SIM_REG_XAR6` | `dsp32_regs::XAR6` | 9 | XAR6 | 辅助寄存器 6（帧指针 FP） |
| `PILOT_SIM_REG_XAR7` | `dsp32_regs::XAR7` | 10 | XAR7 | 辅助寄存器 7 |
| `PILOT_SIM_REG_SP` | `dsp32_regs::SP` | 11 | SP | 栈指针 |
| `PILOT_SIM_REG_DP` | `dsp32_regs::DP` | 12 | DP | 数据页指针 |
| `PILOT_SIM_REG_ST0` | `dsp32_regs::ST0` | 13 | ST0 | 状态寄存器 0 |
| `PILOT_SIM_REG_ST1` | `dsp32_regs::ST1` | 14 | ST1 | 状态寄存器 1 |
| `PILOT_SIM_REG_PC` | `dsp32_regs::PC` | 15 | PC | 程序计数器 |
| `PILOT_SIM_REG_RPC` | `dsp32_regs::RPC` | 16 | RPC | 返回程序计数器 |
| `PILOT_SIM_REG_P` | `dsp32_regs::P` | 17 | P | 乘积寄存器 |
| `PILOT_SIM_REG_XT` | `dsp32_regs::XT` | 18 | XT | 乘法临时寄存器 |
| `PILOT_SIM_REG_IFR` | `dsp32_regs::IFR` | 19 | IFR | 中断标志寄存器 |
| `PILOT_SIM_REG_IER` | `dsp32_regs::IER` | 20 | IER | 中断使能寄存器 |

---

## 14. GPIO 地址常量

DSP2803x GPIO 字地址，用于 `pilot_sim_gpio_read` / `pilot_sim_gpio_write` / `pilot_sim_gpio_toggle`。

| C 宏 | Rust 常量 | 字地址 | 说明 |
|------|-----------|-------:|------|
| `PILOT_SIM_GPIO_GPACTRL` | `dsp2803x_gpio::GPACTRL` | `0x6F80` | 端口 A 控制寄存器 |
| — | `dsp2803x_gpio::GPAQSEL1` | `0x6F82` | 端口 A 输入限定控制 |
| — | `dsp2803x_gpio::GPAMUX1` | `0x6F86` | 端口 A 复用寄存器 1 |
| — | `dsp2803x_gpio::GPAMUX2` | `0x6F88` | 端口 A 复用寄存器 2 |
| — | `dsp2803x_gpio::GPADIR` | `0x6F8A` | 端口 A 方向寄存器 |
| — | `dsp2803x_gpio::GPAPUD` | `0x6F8C` | 端口 A 上拉禁用寄存器 |
| `PILOT_SIM_GPIO_GPADAT` | `dsp2803x_gpio::GPADAT` | `0x6FC0` | 端口 A 数据寄存器 |
| `PILOT_SIM_GPIO_GPASET` | `dsp2803x_gpio::GPASET` | `0x6FC4` | 端口 A 置位寄存器 |
| `PILOT_SIM_GPIO_GPACLEAR` | `dsp2803x_gpio::GPACLEAR` | `0x6FC6` | 端口 A 清除寄存器 |
| `PILOT_SIM_GPIO_GPATOGGLE` | `dsp2803x_gpio::GPATOGGLE` | `0x6FC8` | 端口 A 翻转寄存器 |
| `PILOT_SIM_GPIO_GPBDAT` | `dsp2803x_gpio::GPBDAT` | `0x6FE0` | 端口 B 数据寄存器 |

---

## 快速示例

### C

```c
#include "pilot_sim.h"
#include <stdio.h>

int main(void) {
    PilotSimHandle *sim = pilot_sim_create_dsp2803x();
    LoadInfoHandle *info = pilot_sim_load_firmware(sim, "firmware.out");
    pilot_sim_boot(sim, info);
    pilot_sim_step(sim, 10000);

    uint64_t pc;
    pilot_sim_reg_read(sim, PILOT_SIM_REG_PC, &pc);
    printf("PC = 0x%08lX\n", pc);

    // 时间旅行调试
    pilot_sim_tt_enable(sim);
    pilot_sim_step(sim, 1000);
    uint64_t snap;
    pilot_sim_snapshot(sim, &snap);
    pilot_sim_step(sim, 5000);
    pilot_sim_seek(sim, snap);   // 回到快照
    pilot_sim_tt_disable(sim);

    pilot_sim_destroy_load_info(info);
    pilot_sim_destroy(sim);
    return 0;
}
```

### Rust

```rust
use dsp2803xx_sim::prelude::*;

fn main() -> Result<(), FfiError> {
    let mut sim = PilotSim::new_dsp2803x()?;
    let info = sim.load_firmware("firmware.out")?;
    sim.boot(&info)?;
    sim.step(10000)?;

    let pc = sim.reg_read(dsp32_regs::PC)?;
    println!("PC = 0x{:08X}", pc);

    // 时间旅行调试
    sim.tt_enable()?;
    sim.step(1000)?;
    let snap = sim.snapshot()?;
    sim.step(5000)?;
    sim.seek(snap)?;   // 回到快照
    sim.tt_disable()?;

    Ok(())
}
```
