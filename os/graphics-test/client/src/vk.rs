//! Vulkan presenting to the Wayland surface (VK_KHR_wayland_surface),
//! through the Vulkan loader (libvulkan.so.1). Each frame clears the
//! swapchain image with vkCmdClearColorImage; no shader.

use ash::{khr, vk};

use crate::{Args, Result, Stats, srgb_to_linear, window::Window};

fn err(what: &str) -> impl Fn(vk::Result) -> String + '_ {
    move |e| format!("{what}: {e:?}")
}

struct Swapchain {
    handle: vk::SwapchainKHR,
    images: Vec<vk::Image>,
    done: Vec<vk::Semaphore>,
    extent: vk::Extent2D,
    format: vk::Format,
}

fn is_srgb(f: vk::Format) -> bool {
    matches!(f, vk::Format::B8G8R8A8_SRGB | vk::Format::R8G8B8A8_SRGB | vk::Format::A8B8G8R8_SRGB_PACK32)
}

#[allow(clippy::too_many_arguments)]
fn make_swapchain(
    device: &ash::Device,
    surf_fn: &khr::surface::Instance,
    sc_fn: &khr::swapchain::Device,
    pd: vk::PhysicalDevice,
    surface: vk::SurfaceKHR,
    want: (u32, u32),
    present_mode: vk::PresentModeKHR,
    old: Option<&Swapchain>,
    announce: bool,
) -> Result<Swapchain> {
    let caps = unsafe { surf_fn.get_physical_device_surface_capabilities(pd, surface) }.map_err(err("surface capabilities"))?;
    let formats = unsafe { surf_fn.get_physical_device_surface_formats(pd, surface) }.map_err(err("surface formats"))?;
    // UNORM, so that the colour's bytes are stored as given.
    let fmt = formats
        .iter()
        .find(|f| f.format == vk::Format::B8G8R8A8_UNORM)
        .or_else(|| formats.iter().find(|f| f.format == vk::Format::R8G8B8A8_UNORM))
        .or(formats.first())
        .copied()
        .ok_or("the surface offers no format")?;
    let extent = if caps.current_extent.width != u32::MAX {
        caps.current_extent
    } else {
        vk::Extent2D {
            width: want.0.clamp(caps.min_image_extent.width, caps.max_image_extent.width.max(1)),
            height: want.1.clamp(caps.min_image_extent.height, caps.max_image_extent.height.max(1)),
        }
    };
    let mut count = caps.min_image_count + 1;
    if caps.max_image_count > 0 {
        count = count.min(caps.max_image_count);
    }
    let alpha = [vk::CompositeAlphaFlagsKHR::OPAQUE, vk::CompositeAlphaFlagsKHR::INHERIT, vk::CompositeAlphaFlagsKHR::PRE_MULTIPLIED]
        .into_iter()
        .find(|a| caps.supported_composite_alpha.contains(*a))
        .unwrap_or(vk::CompositeAlphaFlagsKHR::POST_MULTIPLIED);
    if !caps.supported_usage_flags.contains(vk::ImageUsageFlags::TRANSFER_DST) {
        return Err("the swapchain images cannot be cleared (no TRANSFER_DST usage)".into());
    }
    if announce {
        let all: Vec<String> = formats.iter().map(|f| format!("{:?}/{:?}", f.format, f.color_space)).collect();
        println!(
            "vulkan: surface formats [{}]; chosen {:?} {:?}, present mode {:?}, composite alpha {:?}, {} images",
            all.join(", "), fmt.format, fmt.color_space, present_mode, alpha, count
        );
    }
    let info = vk::SwapchainCreateInfoKHR::default()
        .surface(surface)
        .min_image_count(count)
        .image_format(fmt.format)
        .image_color_space(fmt.color_space)
        .image_extent(extent)
        .image_array_layers(1)
        .image_usage(vk::ImageUsageFlags::TRANSFER_DST | vk::ImageUsageFlags::COLOR_ATTACHMENT)
        .image_sharing_mode(vk::SharingMode::EXCLUSIVE)
        .pre_transform(vk::SurfaceTransformFlagsKHR::IDENTITY)
        .composite_alpha(alpha)
        .present_mode(present_mode)
        .clipped(true)
        .old_swapchain(old.map(|o| o.handle).unwrap_or_default());
    let handle = unsafe { sc_fn.create_swapchain(&info, None) }.map_err(err("vkCreateSwapchainKHR"))?;
    let images = unsafe { sc_fn.get_swapchain_images(handle) }.map_err(err("swapchain images"))?;
    let done = images
        .iter()
        .map(|_| unsafe { device.create_semaphore(&vk::SemaphoreCreateInfo::default(), None) })
        .collect::<std::result::Result<Vec<_>, _>>()
        .map_err(err("semaphore"))?;
    Ok(Swapchain { handle, images, done, extent, format: fmt.format })
}

fn destroy_swapchain(device: &ash::Device, sc_fn: &khr::swapchain::Device, sc: Swapchain) {
    unsafe {
        for s in sc.done {
            device.destroy_semaphore(s, None);
        }
        sc_fn.destroy_swapchain(sc.handle, None);
    }
}

pub fn run(win: &mut Window, args: &Args) -> Result<()> {
    let entry = unsafe { ash::Entry::load() }.map_err(|e| format!("loading the Vulkan loader: {e}"))?;
    let app = vk::ApplicationInfo::default().application_name(c"rouge-gfx-client").api_version(vk::API_VERSION_1_2);
    let exts = [khr::surface::NAME.as_ptr(), khr::wayland_surface::NAME.as_ptr()];
    let instance = unsafe { entry.create_instance(&vk::InstanceCreateInfo::default().application_info(&app).enabled_extension_names(&exts), None) }
        .map_err(err("vkCreateInstance"))?;
    let surf_fn = khr::surface::Instance::new(&entry, &instance);
    let wl_fn = khr::wayland_surface::Instance::new(&entry, &instance);
    let surface = unsafe {
        wl_fn.create_wayland_surface(&vk::WaylandSurfaceCreateInfoKHR::default().display(win.display_ptr()).surface(win.surface_ptr()), None)
    }
    .map_err(err("vkCreateWaylandSurfaceKHR"))?;

    // Every device, then the first that can present here, a real GPU
    // before a CPU implementation (lavapipe).
    let pds = unsafe { instance.enumerate_physical_devices() }.map_err(err("enumerate devices"))?;
    let mut candidates = Vec::new();
    for pd in &pds {
        let props = unsafe { instance.get_physical_device_properties(*pd) };
        let name = props.device_name_as_c_str().unwrap_or(c"?").to_string_lossy().into_owned();
        let mut driver = String::from("?");
        if props.api_version >= vk::API_VERSION_1_2 {
            let mut drv = vk::PhysicalDeviceDriverProperties::default();
            let mut p2 = vk::PhysicalDeviceProperties2::default().push_next(&mut drv);
            unsafe { instance.get_physical_device_properties2(*pd, &mut p2) };
            let n = drv.driver_name_as_c_str().unwrap_or(c"?").to_string_lossy().into_owned();
            let i = drv.driver_info_as_c_str().unwrap_or(c"").to_string_lossy().into_owned();
            driver = format!("{n} ({:?}) {i}", drv.driver_id);
        }
        let queues = unsafe { instance.get_physical_device_queue_family_properties(*pd) };
        let q = queues.iter().enumerate().find(|(i, f)| {
            f.queue_flags.contains(vk::QueueFlags::GRAPHICS)
                && unsafe { surf_fn.get_physical_device_surface_support(*pd, *i as u32, surface) }.unwrap_or(false)
        });
        println!(
            "vulkan: device \"{name}\", type {:?}, API {}.{}.{}, driver {driver}, can present here: {}",
            props.device_type,
            vk::api_version_major(props.api_version),
            vk::api_version_minor(props.api_version),
            vk::api_version_patch(props.api_version),
            q.is_some()
        );
        if let Some((qi, _)) = q {
            let rank = if props.device_type == vk::PhysicalDeviceType::CPU { 1 } else { 0 };
            candidates.push((rank, *pd, qi as u32, name));
        }
    }
    candidates.sort_by_key(|c| c.0);
    let (_, pd, qfi, name) = candidates.into_iter().next().ok_or("no Vulkan device can present to this surface")?;
    println!("vulkan: using \"{name}\"");

    let prio = [1.0f32];
    let qinfo = [vk::DeviceQueueCreateInfo::default().queue_family_index(qfi).queue_priorities(&prio)];
    let dexts = [khr::swapchain::NAME.as_ptr()];
    let device = unsafe { instance.create_device(pd, &vk::DeviceCreateInfo::default().queue_create_infos(&qinfo).enabled_extension_names(&dexts), None) }
        .map_err(err("vkCreateDevice"))?;
    let queue = unsafe { device.get_device_queue(qfi, 0) };
    let sc_fn = khr::swapchain::Device::new(&instance, &device);

    let modes = unsafe { surf_fn.get_physical_device_surface_present_modes(pd, surface) }.map_err(err("present modes"))?;
    println!("vulkan: present modes {modes:?}");
    let present_mode = match args.present_mode.as_str() {
        "mailbox" if modes.contains(&vk::PresentModeKHR::MAILBOX) => vk::PresentModeKHR::MAILBOX,
        "immediate" if modes.contains(&vk::PresentModeKHR::IMMEDIATE) => vk::PresentModeKHR::IMMEDIATE,
        "default" => modes.first().copied().unwrap_or(vk::PresentModeKHR::FIFO),
        _ => vk::PresentModeKHR::FIFO,
    };

    let pool = unsafe {
        device.create_command_pool(
            &vk::CommandPoolCreateInfo::default().queue_family_index(qfi).flags(vk::CommandPoolCreateFlags::RESET_COMMAND_BUFFER),
            None,
        )
    }
    .map_err(err("command pool"))?;
    let cmd = unsafe {
        device.allocate_command_buffers(&vk::CommandBufferAllocateInfo::default().command_pool(pool).level(vk::CommandBufferLevel::PRIMARY).command_buffer_count(1))
    }
    .map_err(err("command buffer"))?[0];
    let fence = unsafe { device.create_fence(&vk::FenceCreateInfo::default().flags(vk::FenceCreateFlags::SIGNALED), None) }.map_err(err("fence"))?;
    let acquired = unsafe { device.create_semaphore(&vk::SemaphoreCreateInfo::default(), None) }.map_err(err("semaphore"))?;

    let mut size = win.buffer_size();
    let mut sc = make_swapchain(&device, &surf_fn, &sc_fn, pd, surface, size, present_mode, None, true)?;
    println!("vulkan: buffer {}x{} at scale {:.3}", sc.extent.width, sc.extent.height, win.scale());
    let range = vk::ImageSubresourceRange::default().aspect_mask(vk::ImageAspectFlags::COLOR).level_count(1).layer_count(1);
    let mut stats = Stats::new("vulkan", args.seconds);
    let mut recreate = false;
    while !stats.done() && !win.state.closed {
        win.dispatch_timeout(0)?;
        let want = win.buffer_size();
        if recreate || want != size {
            size = want;
            unsafe { device.device_wait_idle() }.ok();
            let new = make_swapchain(&device, &surf_fn, &sc_fn, pd, surface, size, present_mode, Some(&sc), false)?;
            destroy_swapchain(&device, &sc_fn, std::mem::replace(&mut sc, new));
            println!("vulkan: buffer {}x{} at scale {:.3}", sc.extent.width, sc.extent.height, win.scale());
            recreate = false;
        }
        let c = if is_srgb(sc.format) { args.color.map(|v| srgb_to_linear(v) as f32) } else { args.color.map(|v| v as f32 / 255.0) };
        let clear = vk::ClearColorValue { float32: [c[0], c[1], c[2], 1.0] };
        unsafe { device.wait_for_fences(&[fence], true, u64::MAX) }.map_err(err("wait for fence"))?;
        // A bounded wait, so that the end of the run and the window's
        // events are still seen while the compositor holds every image.
        let idx = match unsafe { sc_fn.acquire_next_image(sc.handle, 200_000_000, acquired, vk::Fence::null()) } {
            Ok((i, suboptimal)) => {
                recreate = suboptimal;
                i
            }
            Err(vk::Result::ERROR_OUT_OF_DATE_KHR) => {
                recreate = true;
                continue;
            }
            Err(vk::Result::TIMEOUT) | Err(vk::Result::NOT_READY) => continue,
            Err(e) => return Err(format!("vkAcquireNextImageKHR: {e:?}")),
        };
        let image = sc.images[idx as usize];
        unsafe {
            device.reset_fences(&[fence]).map_err(err("reset fence"))?;
            device.reset_command_buffer(cmd, vk::CommandBufferResetFlags::empty()).map_err(err("reset command buffer"))?;
            device
                .begin_command_buffer(cmd, &vk::CommandBufferBeginInfo::default().flags(vk::CommandBufferUsageFlags::ONE_TIME_SUBMIT))
                .map_err(err("begin"))?;
            let to_dst = vk::ImageMemoryBarrier::default()
                .src_access_mask(vk::AccessFlags::empty())
                .dst_access_mask(vk::AccessFlags::TRANSFER_WRITE)
                .old_layout(vk::ImageLayout::UNDEFINED)
                .new_layout(vk::ImageLayout::TRANSFER_DST_OPTIMAL)
                .src_queue_family_index(vk::QUEUE_FAMILY_IGNORED)
                .dst_queue_family_index(vk::QUEUE_FAMILY_IGNORED)
                .image(image)
                .subresource_range(range);
            device.cmd_pipeline_barrier(cmd, vk::PipelineStageFlags::TRANSFER, vk::PipelineStageFlags::TRANSFER, vk::DependencyFlags::empty(), &[], &[], &[to_dst]);
            device.cmd_clear_color_image(cmd, image, vk::ImageLayout::TRANSFER_DST_OPTIMAL, &clear, &[range]);
            let to_present = vk::ImageMemoryBarrier::default()
                .src_access_mask(vk::AccessFlags::TRANSFER_WRITE)
                .dst_access_mask(vk::AccessFlags::empty())
                .old_layout(vk::ImageLayout::TRANSFER_DST_OPTIMAL)
                .new_layout(vk::ImageLayout::PRESENT_SRC_KHR)
                .src_queue_family_index(vk::QUEUE_FAMILY_IGNORED)
                .dst_queue_family_index(vk::QUEUE_FAMILY_IGNORED)
                .image(image)
                .subresource_range(range);
            device.cmd_pipeline_barrier(cmd, vk::PipelineStageFlags::TRANSFER, vk::PipelineStageFlags::BOTTOM_OF_PIPE, vk::DependencyFlags::empty(), &[], &[], &[to_present]);
            device.end_command_buffer(cmd).map_err(err("end"))?;
            let waits = [acquired];
            let stages = [vk::PipelineStageFlags::TRANSFER];
            let cmds = [cmd];
            let signals = [sc.done[idx as usize]];
            let submit = vk::SubmitInfo::default().wait_semaphores(&waits).wait_dst_stage_mask(&stages).command_buffers(&cmds).signal_semaphores(&signals);
            device.queue_submit(queue, &[submit], fence).map_err(err("vkQueueSubmit"))?;
            let scs = [sc.handle];
            let idxs = [idx];
            match sc_fn.queue_present(queue, &vk::PresentInfoKHR::default().wait_semaphores(&signals).swapchains(&scs).image_indices(&idxs)) {
                Ok(suboptimal) => recreate |= suboptimal,
                Err(vk::Result::ERROR_OUT_OF_DATE_KHR) => recreate = true,
                Err(e) => return Err(format!("vkQueuePresentKHR: {e:?}")),
            }
        }
        stats.frame();
    }
    stats.finish();
    unsafe {
        device.device_wait_idle().ok();
        destroy_swapchain(&device, &sc_fn, sc);
        device.destroy_semaphore(acquired, None);
        device.destroy_fence(fence, None);
        device.destroy_command_pool(pool, None);
        device.destroy_device(None);
        surf_fn.destroy_surface(surface, None);
        instance.destroy_instance(None);
    }
    Ok(())
}
