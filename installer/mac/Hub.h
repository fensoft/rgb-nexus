#include <stdbool.h>
#include <stdint.h>
void hub_start(void);
char *hub_info(bool list);
void hub_free(char *p);
void hub_enable(uint32_t index, bool on);
void hub_suspend(bool on);
void hub_idle(void);
void hub_render(uint32_t index, float time, float brightness, uint8_t *pixels);
char *hub_settings(const char *id, const char *input);
