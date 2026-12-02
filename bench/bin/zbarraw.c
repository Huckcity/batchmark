/* Decode a binary PGM (P5) with zbar's raw Y800 API, bypassing GraphicsMagick. */
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <zbar.h>

int main(int argc, char **argv) {
    if (argc < 2) { fprintf(stderr, "usage: zbarraw file.pgm\n"); return 2; }
    FILE *f = fopen(argv[1], "rb");
    if (!f) { perror("open"); return 2; }
    char magic[3] = {0};
    int w = 0, h = 0, maxv = 0;
    if (fscanf(f, "%2s %d %d %d", magic, &w, &h, &maxv) != 4 || strcmp(magic, "P5") != 0) {
        fprintf(stderr, "not a P5 PGM\n"); return 2;
    }
    fgetc(f);
    if (w <= 0 || h <= 0) return 2;
    unsigned char *buf = malloc((size_t)w * (size_t)h);
    if (!buf) return 2;
    if (fread(buf, 1, (size_t)w * (size_t)h, f) != (size_t)w * (size_t)h) return 2;
    fclose(f);

    zbar_image_scanner_t *scanner = zbar_image_scanner_create();
    zbar_image_scanner_set_config(scanner, 0, ZBAR_CFG_ENABLE, 1);
    zbar_image_t *image = zbar_image_create();
    zbar_image_set_format(image, zbar_fourcc('Y','8','0','0'));
    zbar_image_set_size(image, (unsigned)w, (unsigned)h);
    zbar_image_set_data(image, buf, (unsigned long)w * (unsigned long)h, NULL);
    zbar_scan_image(scanner, image);

    int found = 0;
    for (const zbar_symbol_t *symbol = zbar_image_first_symbol(image); symbol;
         symbol = zbar_symbol_next(symbol)) {
        const char *data = zbar_symbol_get_data(symbol);
        if (data) { printf("%s\n", data); found++; }
    }
    zbar_image_destroy(image);
    zbar_image_scanner_destroy(scanner);
    free(buf);
    return found ? 0 : 4;
}
