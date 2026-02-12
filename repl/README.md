# REPL 平台配置文件

除了使用 `PilotSim::new_dsp2803x()` 创建预设芯片，还可以通过 **`.repl` 平台描述文件** 以声明式方式定义完整的芯片配置——包括内存映射、外设实例、中断连接和初始化脚本。

## 使用方式

```rust
use dsp2803xx_sim::prelude::*;

fn main() -> Result<(), FfiError> {
    // 从 .repl 文件创建模拟器（一个文件定义整个芯片）
    let mut sim = PilotSim::from_repl("repl/dsp2803x.repl")?;

    let info = sim.load_firmware("firmware.out")?;
    sim.boot(&info)?;
    sim.step(10000)?;
    Ok(())
}
```


### 内存区域定义

```
// 名称: Memory.MappedMemory @ sysbus 基地址
//     size: 字节大小
m0_saram: Memory.MappedMemory @ sysbus 0x00000000
    size: 0x00000400
```

### 外设实例定义（带地址范围和属性）

```
// 名称: 类型 @ sysbus <基地址, +大小>
gpio: GPIOPort.DSP32_GPIO @ sysbus <0x00006F80, +0x80>
    numberOfPinsA: 32
    numberOfPinsB: 32
    numberOfAIO: 16
```

### 中断连接

```
// -> 目标外设@中断组号
timer0: Timers.DSP32_Timer @ sysbus <0x00007020, +0x10>
    -> pie@3

adc: Analog.DSP32_ADC @ sysbus <0x00007100, +0x80>
    numberOfChannels: 16
    -> pie@1
```

### CPU 定义

```
cpu: CPU.DSP32 @ sysbus
    cpuType: "ti-c2000"
```

### 系统总线初始化脚本

```
sysbus:
    init:
        Tag <0x00000000, 0x00000003> "M0_SARAM" 0x00000000
        WriteWord 0x7AF900 0x0006
```

## 地址约定

TI C28x 采用 **字寻址**（16-bit word）。`.repl` 文件中所有地址均为 **字地址**，引擎内部自动转换为字节地址（`byte_addr = word_addr × 2`）。

## 预置配置

本目录提供了 DSP2803x 的完整平台描述：

| 文件 | 描述 |
|------|------|
| `dsp2803x.repl` | TMS320F2803x 完整内存映射，包含 M0/M1 SARAM、L0-L3 SARAM、Flash、OTP、Boot ROM，以及 GPIO、ePWM1-7、eCAP1、eQEP1、SCI-A、SPI-A/B、I2C-A、ADC、PIE、CPU Timer、SysCtrl、CLA 等外设 |

## 适用场景

- **标准芯片仿真**：直接使用预置 `.repl`，完整还原 DSP2803x 内存映射和外设布局
- **自定义芯片**：复制 `.repl` 文件后修改，增减内存或外设
- **快速切换配置**：不同测试场景使用不同 `.repl` 文件，无需重新编译
- **团队协作**：将芯片配置纳入版本控制，统一开发环境
