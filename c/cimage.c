#include <stdlib.h>
#include <string.h>
#include "cimage.h"

CImage* cimage_create(const uint32_t width, const uint32_t height, const uint8_t channels)
{
    CImage* img;

    if (width == 0 || height == 0 || channels == 0)
        return NULL;

    img = calloc(1, sizeof(CImage));
    if (!img)
    {
        return NULL;
    }

    img->data = malloc(width * height * channels);
    if (!img->data)
    {
        free(img);
        return NULL;
    }

    img->width = width;
    img->height = height;
    img-> channels = channels;

    return img;
}

void cimage_destroy(CImage* const image)
{
    if (!image) return;

    if (image->data)
    {
        free(image->data);
        image->data = NULL;
    }

    free(image);
}

CImage* cimage_create_ext_buff(const uint32_t width, const uint32_t height, const uint8_t channels, uint8_t* data)
{
    CImage* img;

    if ( width == 0 || height == 0 || channels == 0 )
        return NULL;

    if ( !data )
        return NULL;

    img = calloc( 1, sizeof(CImage) );
    if ( !img )
        return NULL;

    img->data = data;
    img->width = width;
    img->height = height;
    img-> channels = channels;

    return img;
}

void cimage_destroy_ext_buff(CImage* const image)
{
    if (!image) return;
    
    image->data = NULL;

    free(image);
}


CImage* cimage_clone(const CImage* const inImg)
{
    CImage* outImg;

    if (!inImg || !inImg->data) return NULL;

    outImg = cimage_create( inImg->width, inImg->height, inImg->channels );
    if ( !outImg ) return NULL;

    memcpy(outImg-> data, inImg->data, inImg->width * inImg->height * inImg->channels);

    return outImg;
}

CImage* cimage_grayscale_c(const CImage* const image)
{
    CImage* gray;
    uint32_t stride;
    float r, g, b, v;

    if (!image || !image->data)
        return NULL;

    if ( image->channels == 1 )
        return cimage_clone(image);

    if (image->channels < 3)
        return NULL;

    stride = image->width * image->channels;

    gray = cimage_create(image->width, image->height, 1);
    
    for (uint32_t x = 0; x < image->width; x++ )
    {
        for (uint32_t y = 0; y < image->height; y++)
        {
            r = image->data[y * stride +  x * image->channels];
            g = image->data[y * stride +  x * image->channels + 1];
            b = image->data[y * stride +  x * image->channels + 2];

            v = (uint32_t) 0.299f * r  + 0.587f * g + 0.114f * b;

            gray->data[y * gray->width + x] = v;
        }
    }

    return gray;
}