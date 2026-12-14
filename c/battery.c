#include "battery.h"

int32_t battery_mv(uint32_t channel) {
    switch (channel) {
        case 0: return 1000;
        case 1: return 1500;
        case 2: return -5;
        case 3: return 2500;
        default: return -2;
    }
}
