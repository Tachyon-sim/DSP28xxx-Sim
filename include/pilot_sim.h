/**
 * @file pilot_sim.h
 * @brief PilotSim Chip Simulator — C API
 * @version 0.3.0
 *
 * This header declares the complete public C interface of libpilot_sim.so.
 * All functions are thread-safe at the handle level (one handle = one thread).
 *
 * Error convention:
 *   - Functions returning int: 0 = success, < 0 = error.
 *   - Functions returning a pointer: NULL = error.
 *   - After any error, call pilot_sim_get_last_error() for a human-readable
 *     message (thread-local, overwritten on next error).
 */
#ifndef PILOT_SIM_H
#define PILOT_SIM_H

#include <stddef.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

/* ================================================================
 * Opaque Handle Types
 * ================================================================ */

/** Opaque handle to a chip simulator instance. */
typedef struct PilotSimHandle PilotSimHandle;

/** Opaque handle to firmware load info. */
typedef struct LoadInfoHandle LoadInfoHandle;

/** Opaque handle to a chip builder. */
typedef struct BuilderHandle BuilderHandle;

/* ================================================================
 * Architecture IDs
 * ================================================================ */

#define PILOT_SIM_ARCH_DSP32    0
#define PILOT_SIM_ARCH_ARM      1
#define PILOT_SIM_ARCH_ARM64    2
#define PILOT_SIM_ARCH_RISCV32  3
#define PILOT_SIM_ARCH_RISCV64  4

/* ================================================================
 * Simulator State
 * ================================================================ */

#define PILOT_SIM_STATE_UNINITIALIZED  0
#define PILOT_SIM_STATE_READY          1
#define PILOT_SIM_STATE_RUNNING        2
#define PILOT_SIM_STATE_STOPPED        3
#define PILOT_SIM_STATE_ERROR          4

/* ================================================================
 * Peripheral Vtable
 * ================================================================ */

/**
 * Function-pointer table for custom peripherals.
 *
 * `read` and `write` are REQUIRED (must not be NULL).
 * `reset` and `tick` are optional — set to NULL if not needed.
 *
 * All callbacks receive the same `user_ctx` pointer that was passed
 * to pilot_sim_attach_peripheral / pilot_sim_builder_attach_peripheral.
 * The library does NOT manage the lifetime of user_ctx.
 */
typedef struct PilotSimPeripheralVtable {
    /** Read callback: (ctx, byte_offset, access_size) -> value */
    uint64_t (*read)(void *ctx, uint64_t offset, size_t size);
    /** Write callback: (ctx, byte_offset, access_size, value) */
    void (*write)(void *ctx, uint64_t offset, size_t size, uint64_t value);
    /** Reset callback (optional): (ctx) */
    void (*reset)(void *ctx);
    /** Tick callback (optional): (ctx, cycles) */
    void (*tick)(void *ctx, uint64_t cycles);
} PilotSimPeripheralVtable;

/* ================================================================
 * Error Query
 * ================================================================ */

/**
 * Get the last error message (thread-local).
 * @return NUL-terminated string, or NULL if no error occurred.
 *         The pointer is valid until the next error-producing call on the
 *         same thread.
 */
const char *pilot_sim_get_last_error(void);

/* ================================================================
 * Creation / Destruction
 * ================================================================ */

/** Create a DSP2803x simulator. @return Handle, or NULL on failure. */
PilotSimHandle *pilot_sim_create_dsp2803x(void);

/** Create a DSP28035 simulator. @return Handle, or NULL on failure. */
PilotSimHandle *pilot_sim_create_dsp28035(void);

/**
 * Create a simulator from a REPL configuration file.
 * @param repl_path  Path to the .repl file (UTF-8).
 * @return Handle, or NULL on failure.
 */
PilotSimHandle *pilot_sim_create_from_repl(const char *repl_path);

/**
 * Destroy a simulator instance.
 * Safe to call with NULL (no-op).
 */
void pilot_sim_destroy(PilotSimHandle *handle);

/* ================================================================
 * Firmware Loading
 * ================================================================ */

/**
 * Load firmware from a file (ELF / TI COFF).
 * @return LoadInfoHandle, or NULL on failure.
 */
LoadInfoHandle *pilot_sim_load_firmware(PilotSimHandle *handle,
                                        const char *firmware_path);

/** Destroy a LoadInfo handle. Safe to call with NULL. */
void pilot_sim_destroy_load_info(LoadInfoHandle *handle);

/* ================================================================
 * LoadInfo Accessors
 * ================================================================ */

/** Firmware entry point (byte address). Returns 0 if handle is NULL. */
uint64_t pilot_sim_load_info_entry_point(LoadInfoHandle *handle);

/** Stack base (word address for DSP). Returns 0 if handle is NULL. */
uint64_t pilot_sim_load_info_stack_base(LoadInfoHandle *handle);

/** Stack size in bytes. Returns 0 if handle is NULL. */
size_t   pilot_sim_load_info_stack_size(LoadInfoHandle *handle);

/* ================================================================
 * Boot
 * ================================================================ */

/**
 * Boot the simulator with loaded firmware.
 * @return 0 on success, < 0 on error.
 */
int pilot_sim_boot(PilotSimHandle *handle, LoadInfoHandle *load_info);

/* ================================================================
 * Execution Control
 * ================================================================ */

/** Step N instructions. */
int pilot_sim_step(PilotSimHandle *handle, uint64_t count);

/** Start continuous execution (timeout_us = 0 → no timeout). */
int pilot_sim_start(PilotSimHandle *handle, uint64_t timeout_us);

/** Start execution at a specific byte address. */
int pilot_sim_start_at(PilotSimHandle *handle,
                       uint64_t start_addr, uint64_t timeout_us);

/** Run until a specific byte address is reached. */
int pilot_sim_run_until(PilotSimHandle *handle,
                        uint64_t until_addr, uint64_t timeout_us);

/** Stop execution. */
int pilot_sim_stop(PilotSimHandle *handle);

/** Reset the simulator. */
int pilot_sim_reset(PilotSimHandle *handle);

/* ================================================================
 * Memory Operations
 * ================================================================ */

/** Read `len` bytes from address `addr` into `buf`. */
int pilot_sim_mem_read(PilotSimHandle *handle,
                       uint64_t addr, uint8_t *buf, size_t len);

/** Write `len` bytes from `data` to address `addr`. */
int pilot_sim_mem_write(PilotSimHandle *handle,
                        uint64_t addr, const uint8_t *data, size_t len);

/** Dynamically add a memory region at runtime. */
int pilot_sim_add_memory(PilotSimHandle *handle, uint64_t base, size_t size);

/* ================================================================
 * Register Operations
 * ================================================================ */

/** Read a register. Result is written to *value. */
int pilot_sim_reg_read(PilotSimHandle *handle, int reg, uint64_t *value);

/** Write a register. */
int pilot_sim_reg_write(PilotSimHandle *handle, int reg, uint64_t value);

/* ================================================================
 * GPIO Operations  (word addresses — DSP converts internally)
 * ================================================================ */

/** Read a 16-bit GPIO port. Result is written to *value. */
int pilot_sim_gpio_read(PilotSimHandle *handle,
                        uint64_t gpio_addr, uint16_t *value);

/** Write a 16-bit GPIO port. */
int pilot_sim_gpio_write(PilotSimHandle *handle,
                         uint64_t gpio_addr, uint16_t value);

/** Toggle a 16-bit GPIO port. */
int pilot_sim_gpio_toggle(PilotSimHandle *handle, uint64_t gpio_addr);

/* ================================================================
 * Peripherals
 * ================================================================ */

/**
 * Attach a custom peripheral to a running simulator.
 *
 * @param handle     Simulator handle.
 * @param name       Peripheral name (UTF-8 C string).
 * @param base_addr  Base address (word addr for DSP, byte for others).
 * @param size       Register space size in bytes.
 * @param user_ctx   Opaque pointer forwarded to all vtable callbacks.
 * @param vtable     Pointer to function-pointer table. The library makes
 *                   a copy; the caller may free vtable after the call.
 * @return 0 on success, < 0 on error.
 */
int pilot_sim_attach_peripheral(PilotSimHandle *handle,
                                const char *name,
                                uint64_t base_addr,
                                size_t size,
                                void *user_ctx,
                                const PilotSimPeripheralVtable *vtable);

/* ================================================================
 * Query
 * ================================================================ */

/**
 * Get the current simulator state.
 * @return One of PILOT_SIM_STATE_* constants, or -1 if handle is NULL.
 */
int pilot_sim_get_state(PilotSimHandle *handle);

/**
 * Get the architecture.
 * @return One of PILOT_SIM_ARCH_* constants, or -1 if handle is NULL.
 */
int pilot_sim_get_arch(PilotSimHandle *handle);

/** Get the library version string (never NULL, static lifetime). */
const char *pilot_sim_version(void);

/* ================================================================
 * ChipBuilder API
 * ================================================================ */

/**
 * Create a new ChipBuilder.
 * @param arch_id  One of PILOT_SIM_ARCH_* constants.
 * @return Builder handle, or NULL on failure.
 */
BuilderHandle *pilot_sim_builder_new(int arch_id);

/**
 * Add a memory region.
 * @param name  Region name (UTF-8), or NULL for anonymous.
 */
int pilot_sim_builder_add_memory(BuilderHandle *builder,
                                 uint64_t base, size_t size,
                                 const char *name);

/**
 * Attach a peripheral to the builder.
 * Same semantics as pilot_sim_attach_peripheral.
 */
int pilot_sim_builder_attach_peripheral(BuilderHandle *builder,
                                        const char *name,
                                        uint64_t base_addr,
                                        size_t size,
                                        void *user_ctx,
                                        const PilotSimPeripheralVtable *vtable);

/**
 * Build the simulator. Consumes the builder (do NOT call
 * pilot_sim_builder_destroy afterwards).
 * @return Simulator handle, or NULL on failure.
 */
PilotSimHandle *pilot_sim_builder_build(BuilderHandle *builder);

/**
 * Destroy the builder without building. Use to cancel.
 * Safe to call with NULL.
 */
void pilot_sim_builder_destroy(BuilderHandle *builder);

/* ================================================================
 * Time-Travel Debugging
 * ================================================================ */

/**
 * Enable time-travel debugging.
 * @return 0 on success, < 0 on error.
 */
int pilot_sim_tt_enable(PilotSimHandle *handle);

/**
 * Disable time-travel debugging and clear all history.
 * @return 0 on success, < 0 on error.
 */
int pilot_sim_tt_disable(PilotSimHandle *handle);

/**
 * Check if time-travel debugging is enabled.
 * @return 1 = enabled, 0 = disabled, -1 = invalid handle.
 */
int pilot_sim_tt_is_enabled(PilotSimHandle *handle);

/**
 * Create a snapshot of the current state.
 * @param out_state_id  On success, receives the state ID.
 * @return 0 on success, < 0 on error.
 */
int pilot_sim_snapshot(PilotSimHandle *handle, uint64_t *out_state_id);

/**
 * Go back N steps in execution history.
 * @param steps       Number of steps to go back.
 * @param out_actual  On success, receives the actual number of steps moved
 *                    (may be less than requested). May be NULL.
 * @return 0 on success, < 0 on error.
 */
int pilot_sim_back(PilotSimHandle *handle, size_t steps, size_t *out_actual);

/**
 * Go forward one step in execution history.
 * @return 0 on success, < 0 on error.
 */
int pilot_sim_forward(PilotSimHandle *handle);

/**
 * Seek to a specific state by ID.
 * @param state_id  State ID obtained from snapshot/fork/checkpoint.
 * @return 0 on success, < 0 on error.
 */
int pilot_sim_seek(PilotSimHandle *handle, uint64_t state_id);

/**
 * Fork from the current state, creating a new branch point.
 * @param out_state_id  On success, receives the fork state ID.
 * @return 0 on success, < 0 on error.
 */
int pilot_sim_fork(PilotSimHandle *handle, uint64_t *out_state_id);

/**
 * Create a named checkpoint (a snapshot with a label).
 * @param label         Checkpoint label (UTF-8 C string).
 * @param out_state_id  On success, receives the checkpoint state ID.
 * @return 0 on success, < 0 on error.
 */
int pilot_sim_checkpoint(PilotSimHandle *handle,
                         const char *label, uint64_t *out_state_id);

/**
 * Get the number of states in history.
 * @return >= 0 = count, -1 = invalid handle.
 */
int64_t pilot_sim_history_len(PilotSimHandle *handle);

/**
 * Get the current cursor depth in history.
 * @return >= 0 = depth, -1 = invalid handle.
 */
int64_t pilot_sim_cursor_depth(PilotSimHandle *handle);

/**
 * Export history as a JSON string.
 * @return Newly allocated C string (caller must free with
 *         pilot_sim_free_string()), or NULL if unavailable.
 */
char *pilot_sim_export_history(PilotSimHandle *handle);

/**
 * Free a string returned by pilot_sim_export_history().
 * Safe to call with NULL.
 */
void pilot_sim_free_string(char *ptr);

/**
 * Run garbage collection on time-travel state history.
 * @param out_freed  On success, receives the number of states freed.
 *                   May be NULL.
 * @return 0 on success, < 0 on error.
 */
int pilot_sim_tt_gc(PilotSimHandle *handle, size_t *out_freed);

/* ================================================================
 * DSP32 Register IDs  (for pilot_sim_reg_read / pilot_sim_reg_write)
 * ================================================================ */

#define PILOT_SIM_REG_ACC    0
#define PILOT_SIM_REG_AH     1
#define PILOT_SIM_REG_AL     2
#define PILOT_SIM_REG_XAR0   3
#define PILOT_SIM_REG_XAR1   4
#define PILOT_SIM_REG_XAR2   5
#define PILOT_SIM_REG_XAR3   6
#define PILOT_SIM_REG_XAR4   7
#define PILOT_SIM_REG_XAR5   8
#define PILOT_SIM_REG_XAR6   9
#define PILOT_SIM_REG_XAR7  10
#define PILOT_SIM_REG_SP    11
#define PILOT_SIM_REG_DP    12
#define PILOT_SIM_REG_ST0   13
#define PILOT_SIM_REG_ST1   14
#define PILOT_SIM_REG_PC    15
#define PILOT_SIM_REG_RPC   16
#define PILOT_SIM_REG_P     17
#define PILOT_SIM_REG_XT    18
#define PILOT_SIM_REG_IFR   19
#define PILOT_SIM_REG_IER   20

/* ================================================================
 * DSP2803x GPIO Word Addresses
 * ================================================================ */

#define PILOT_SIM_GPIO_GPACTRL    0x6F80
#define PILOT_SIM_GPIO_GPADAT     0x6FC0
#define PILOT_SIM_GPIO_GPASET     0x6FC4
#define PILOT_SIM_GPIO_GPACLEAR   0x6FC6
#define PILOT_SIM_GPIO_GPATOGGLE  0x6FC8
#define PILOT_SIM_GPIO_GPBDAT     0x6FE0

#ifdef __cplusplus
}
#endif

#endif /* PILOT_SIM_H */
