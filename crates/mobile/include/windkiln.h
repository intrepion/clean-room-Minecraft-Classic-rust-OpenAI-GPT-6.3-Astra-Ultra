#ifndef WINDKILN_H
#define WINDKILN_H
#include <stdint.h>
#include <stdbool.h>
#ifdef __cplusplus
extern "C" {
#endif
// Call in order on one UI thread. Keep the native surface alive through destroy.
// The view is a UIKit UIView backed by CAMetalLayer or an ANativeWindow.
uint64_t wk_headless(uint32_t seed);
uint64_t wk_create(void *view, uint32_t width, uint32_t height);
void wk_resize(uint64_t handle, uint32_t width, uint32_t height);
void wk_frame(uint64_t handle, float dt_seconds);
void wk_move(uint64_t handle, float forward, float right, float up, bool jump, bool sprint);
void wk_look(uint64_t handle, float yaw_radians, float pitch_radians);
// 1..16 select material. 17 remove, 18 place, 19 flight, 20 reset, 21 undo, 22 redo.
void wk_action(uint64_t handle, int32_t command);
// NULL with zero capacity returns the required size. Never writes partial data.
uint32_t wk_save(uint64_t handle, uint8_t *bytes, uint32_t capacity);
bool wk_load(uint64_t handle, const uint8_t *bytes, uint32_t length);
int32_t wk_selected(uint64_t handle);
bool wk_flying(uint64_t handle);
int32_t wk_lamps(uint64_t handle);
void wk_destroy(uint64_t handle);
#ifdef __cplusplus
}
#endif
#endif
