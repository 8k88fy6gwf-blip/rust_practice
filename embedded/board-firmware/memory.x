/* STM32F411CE (Black Pill) memory map. Adjust for your exact MCU. */
MEMORY
{
  FLASH : ORIGIN = 0x08000000, LENGTH = 512K
  RAM   : ORIGIN = 0x20000000, LENGTH = 128K
}

/* Place the stack at the top of RAM (cortex-m-rt default if not set). */
_stack_start = ORIGIN(RAM) + LENGTH(RAM);
