MEMORY
{
  iram_seg (RX)  : org = 0x40080400, len = 0xFC00
}

ENTRY(_start);

SECTIONS
{
  .text :
  {
    *(.literal)
    *(.text)
  } > iram_seg
}
