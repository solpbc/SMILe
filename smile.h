// SPDX-License-Identifier: MIT
// Copyright (c) 2026 sol pbc
#pragma once
#include <stdint.h>
typedef struct Smile Smile;
// One owner. Release a failed load too. All borrowed spans expire on release.
// Read the frame before the next operation. Size is in floats.
Smile *smile_open(const uint8_t *xml, uint32_t length);
const char *smile_error(const Smile *);
void smile_close(Smile *);
void smile_reset(Smile *);
const float *smile_span(const Smile *, int32_t index, uint32_t *size);
// Premultiplied sRGB RGBA for a layer. Size in bytes.
const uint8_t *smile_pixels(const Smile *, uint32_t index, uint32_t *size);
// Queue 0 begin, 1 rotate, 2 fill opacity, 3 stroke opacity. Zero means success.
int32_t smile_queue(Smile *, int64_t at, const char *id, int32_t kind, float value);
// -2 error, -1 continuous, 0 idle, positive next change in document ms.
int64_t smile_draw(Smile *, int64_t ms, float width, float height);
