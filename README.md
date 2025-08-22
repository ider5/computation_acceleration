# 高性能计算加速演示

这是一个用于演示和基准测试不同计算加速技术的 Rust 项目。项目通过计算一个 1200x800 分辨率的曼德博罗集（Mandelbrot Set）分形，来对比不同优化策略的性能表现。

## 技术实现

项目中包含了四种核心实现，旨在逐级展示性能优化的威力：

1.  `scalar_sequential`
    -   **描述**: 基础实现。使用单线程，逐个像素地进行计算。
    -   **技术**: 无任何并行或优化技术，作为性能基准。

2.  `scalar_parallel`
    -   **描述**: 数据并行实现。利用 `rayon` 库将像素行的计算任务分配到所有可用的 CPU 核心上并行处理。
    -   **技术**: 多线程数据并行 (Data Parallelism)。

3.  `simd_sequential`
    -   **描述**: 指令级并行实现。在单线程上，使用 `wide` 库来利用 CPU 的 SIMD (Single Instruction, Multiple Data) 扩展，一次性计算 4 个像素点（对于 `f64x4`）。
    -   **技术**: 指令级并行 (Instruction-Level Parallelism)。

4.  `simd_parallel`
    -   **描述**: 混合实现。结合了 `rayon` 和 `wide`，在多个 CPU 核心上同时执行 SIMD 计算，以达到最大程度的性能压榨。
    -   **技术**: 数据并行 + 指令级并行。

## 如何运行测试

本项目的核心是其性能基准测试，而非一个可执行程序。请使用 Cargo 的基准测试工具来运行和评估：

```bash
cargo bench
```

## 查看测试报告

`cargo bench` 命令执行完毕后，`criterion` 会生成一份详细的 HTML 性能报告。

你可以在以下路径找到它：

```
./target/criterion/Mandelbrot Implementations/report/index.html
```

在浏览器中打开此 `index.html` 文件，即可看到四种实现性能的详细图表、数据和统计分析，直观地展示了从基础实现到完全优化后的巨大性能差异。
