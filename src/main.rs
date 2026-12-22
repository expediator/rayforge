mod vec3;
mod ray;
mod material;
mod hittable;

use vec3::Vec3;
use ray::Ray;
use material::Material;
use hittable::{Sphere, World, Hittable};
use image::{ImageBuffer, Rgb};
use rayon::prelude::*;

const WIDTH: u32 = 800;
const HEIGHT: u32 = 450;
const SAMPLES: u32 = 32;
const MAX_DEPTH: u32 = 8;

fn ray_color(ray: &Ray, world: &World, depth: u32) -> Vec3 {
    if depth == 0 { return Vec3::ZERO; }

    if let Some((rec, mat)) = world.hit(ray, 0.001, f64::INFINITY) {
        let emitted = mat.emit();
        if let Some((attenuation, scattered)) = mat.scatter(ray, &rec) {
            return emitted + attenuation * ray_color(&scattered, world, depth - 1);
        }
        return emitted;
    }

    // Sky gradient
    let t = 0.5 * (ray.dir.y + 1.0);
    Vec3::new(1.0, 1.0, 1.0) * (1.0 - t) + Vec3::new(0.5, 0.7, 1.0) * t
}

fn scene() -> World {
    let mut objects: Vec<Box<dyn Hittable>> = Vec::new();

    // Ground
    objects.push(Box::new(Sphere {
        center: Vec3::new(0.0, -100.5, -1.0),
        radius: 100.0,
        material: Material::Lambertian { albedo: Vec3::new(0.5, 0.7, 0.3) },
    }));

    // Center glass sphere
    objects.push(Box::new(Sphere {
        center: Vec3::new(0.0, 0.0, -1.0),
        radius: 0.5,
        material: Material::Dielectric { ior: 1.5 },
    }));

    // Left matte
    objects.push(Box::new(Sphere {
        center: Vec3::new(-1.0, 0.0, -1.0),
        radius: 0.5,
        material: Material::Lambertian { albedo: Vec3::new(0.8, 0.2, 0.2) },
    }));

    // Right metal
    objects.push(Box::new(Sphere {
        center: Vec3::new(1.0, 0.0, -1.0),
        radius: 0.5,
        material: Material::Metal { albedo: Vec3::new(0.8, 0.8, 0.9), fuzz: 0.1 },
    }));

    // Emissive light
    objects.push(Box::new(Sphere {
        center: Vec3::new(0.0, 2.0, -1.0),
        radius: 0.5,
        material: Material::Emissive { color: Vec3::new(1.0, 0.9, 0.7), intensity: 4.0 },
    }));

    World(objects)
}

fn main() {
    let world = scene();
    let aspect = WIDTH as f64 / HEIGHT as f64;

    // Camera
    let look_from = Vec3::new(0.0, 1.0, 2.0);
    let look_at = Vec3::new(0.0, 0.0, -1.0);
    let vup = Vec3::new(0.0, 1.0, 0.0);
    let vfov: f64 = 50.0_f64.to_radians();
    let h = (vfov / 2.0).tan();
    let vp_h = 2.0 * h;
    let vp_w = aspect * vp_h;

    let w = (look_from - look_at).normalize();
    let u = vup.cross(w).normalize();
    let v = w.cross(u);

    let horiz = u * vp_w;
    let vert = v * vp_h;
    let lower_left = look_from - horiz / 2.0 - vert / 2.0 - w;

    eprintln!("Rendering {}x{} @ {}spp...", WIDTH, HEIGHT, SAMPLES);

    let total = (WIDTH * HEIGHT) as usize;
    let mut pixels = vec![Rgb([0u8, 0, 0]); total];
    pixels.par_iter_mut().enumerate().for_each(|(i, pixel)| {
        let x = (i as u32) % WIDTH;
        let y = HEIGHT - 1 - (i as u32) / WIDTH;  // flip Y
        let mut color = Vec3::ZERO;
        for _ in 0..SAMPLES {
            let pu = (x as f64 + rand::random::<f64>()) / (WIDTH - 1) as f64;
            let pv = (y as f64 + rand::random::<f64>()) / (HEIGHT - 1) as f64;
            let dir = lower_left + horiz * pu + vert * pv - look_from;
            let ray = Ray::new(look_from, dir);
            color = color + ray_color(&ray, &world, MAX_DEPTH);
        }
        color = color / SAMPLES as f64;
        let r = (color.x.sqrt().clamp(0.0, 1.0) * 255.0) as u8;
        let g = (color.y.sqrt().clamp(0.0, 1.0) * 255.0) as u8;
        let b = (color.z.sqrt().clamp(0.0, 1.0) * 255.0) as u8;
        *pixel = Rgb([r, g, b]);
    });

    let mut img = ImageBuffer::new(WIDTH, HEIGHT);
    for (i, pixel) in pixels.into_iter().enumerate() {
        let x = (i as u32) % WIDTH;
        let y = HEIGHT - 1 - (i as u32) / WIDTH;
        img.put_pixel(x, y, pixel);
    }

    img.save("output.png").expect("failed to save output.png");
    eprintln!("Saved output.png");
}
