#include <stdio.h>
#include <stdlib.h>
#include <stdbool.h>
#include <string.h>
#include <math.h>
#include "pim_ops.h"

int main(void) {
    pim_init();

    int x = 0;
    int* y = (pim_alloc((5) * sizeof(int)));
    (*y) = 5;
    printf("%d\n", (*y));
    while ((x < 3)) {
        printf("%d\n", x);
        x = (x + 1);
    }

    return 0;
}
