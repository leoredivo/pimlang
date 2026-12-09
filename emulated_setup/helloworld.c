#include <stdio.h>
#include <stdlib.h>
#include <stdbool.h>
#include <string.h>
#include <math.h>
#include "pim_ops.h"

int main(void) {
    pim_init();

    int x = 0;
    if (scanf("%d", &x) != 1) exit(1);
    while ((x < 3)) {
        printf("%d\n", x);
        x = (x + 1);
    }

    return 0;
}
