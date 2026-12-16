// SPDX-License-Identifier: MIT OR GPL-2.0-only
/*
 * TEST IMAGE ONLY: a device whose suspend or resume never returns.
 *
 * Built with our kernel (os/elements/kernel/linux.bst) and shipped only in
 * the TEST image (split domain rouge-test, which the product image
 * excludes). It lets the VM tests (os/tests/integrity.py, tests S1 to S3)
 * check what happens when a driver gets stuck while the machine goes to
 * sleep or wakes: the kernel's suspend watchdog (CONFIG_DPM_WATCHDOG) must
 * fire, the panic must be saved in pstore, and the machine must restart by
 * itself (spec 22, "Evidence for a stuck suspend or resume").
 *
 * Loading it adds one platform device, rouge-test-sleep-hang, that does
 * nothing. The parameter `hang` (writable at run time under
 * /sys/module/rouge_test_sleep_hang/parameters/hang) chooses what happens at
 * the next system sleep:
 *
 *   0  nothing (the default): suspend and resume return at once
 *   1  the suspend callback never returns
 *   2  the resume callback never returns
 *
 * Both callbacks run in the main suspend and resume phases, the only ones
 * the suspend watchdog covers.
 */
#include <linux/delay.h>
#include <linux/module.h>
#include <linux/platform_device.h>
#include <linux/pm.h>

#define NAME "rouge-test-sleep-hang"

static int hang;
module_param(hang, int, 0644);
MODULE_PARM_DESC(hang, "0: no hang; 1: suspend never returns; 2: resume never returns");

static struct platform_device *pdev;

static void never_return(struct device *dev, const char *phase)
{
	dev_info(dev, "%s callback entered; it never returns (hang=%d)\n", phase, hang);
	for (;;)
		msleep(1000);
}

static int sleep_hang_suspend(struct device *dev)
{
	if (READ_ONCE(hang) == 1)
		never_return(dev, "suspend");
	dev_dbg(dev, "suspend\n");
	return 0;
}

static int sleep_hang_resume(struct device *dev)
{
	if (READ_ONCE(hang) == 2)
		never_return(dev, "resume");
	dev_dbg(dev, "resume\n");
	return 0;
}

static const struct dev_pm_ops sleep_hang_pm_ops = {
	.suspend = sleep_hang_suspend,
	.resume = sleep_hang_resume,
};

static struct platform_driver sleep_hang_driver = {
	.driver = {
		.name = NAME,
		.pm = &sleep_hang_pm_ops,
	},
};

static int __init sleep_hang_init(void)
{
	int ret;

	ret = platform_driver_register(&sleep_hang_driver);
	if (ret)
		return ret;
	pdev = platform_device_register_simple(NAME, PLATFORM_DEVID_NONE, NULL, 0);
	if (IS_ERR(pdev)) {
		platform_driver_unregister(&sleep_hang_driver);
		return PTR_ERR(pdev);
	}
	dev_info(&pdev->dev, "loaded (hang=%d)\n", hang);
	return 0;
}

static void __exit sleep_hang_exit(void)
{
	platform_device_unregister(pdev);
	platform_driver_unregister(&sleep_hang_driver);
}

module_init(sleep_hang_init);
module_exit(sleep_hang_exit);
MODULE_DESCRIPTION("TEST ONLY: a device whose suspend or resume never returns");
MODULE_LICENSE("Dual MIT/GPL");
