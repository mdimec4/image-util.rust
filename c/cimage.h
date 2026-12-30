#ifndef CIMAGE_H
#define CIMAGE_H

#include <stdint.h>
#include <stddef.h>

typedef struct {
    uint8_t* data;
    uint32_t width;
    uint32_t height;
    uint8_t channels;
} CImage;

CImage* cimage_create(const uint32_t width, const uint32_t height, const uint8_t channels);
void cimage_destroy(CImage* const image);

CImage* cimage_create_ext_buff(const uint32_t width, const uint32_t height, const uint8_t channels, uint8_t* data);
void cimage_destroy_ext_buff(CImage* const image);


CImage* cimage_clone(const CImage* const inImg);
uint8_t cimage_grayscale_into(const CImage* const image, uint8_t* const output);
#endif