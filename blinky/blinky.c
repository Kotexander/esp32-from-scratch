#include <stdint.h>

#define TIMG0_WDTCONFIG_REG (volatile uint32_t *)0x3FF5F048
#define RTC_CNTL_WDTCONFIG0_REG (volatile uint32_t *)0x3FF4808C

#define GPIO_ENABLE_REG (volatile uint32_t *)0x3FF44020
#define GPIO_OUT_REG (volatile uint32_t *)0x3FF44004

#define BIT(x) (1 << (x))

void _start() {
  // turn off watchdog timers
  *RTC_CNTL_WDTCONFIG0_REG = 0;
  *TIMG0_WDTCONFIG_REG = 0;

  // enable GPIO2 wich is my onboard LED
  *GPIO_ENABLE_REG |= BIT(2);

  while (1) {
    for (int i = 0; i < 1000000; i++) {
      *GPIO_OUT_REG |= BIT(2);
    }
    for (int i = 0; i < 1000000; i++) {
      *GPIO_OUT_REG &= ~BIT(2);
    }
  }
}
