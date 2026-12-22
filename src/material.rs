use crate::vec3::Vec3;
use crate::ray::Ray;
use rand::Rng;

pub struct HitRecord {
    pub point: Vec3,
    pub normal: Vec3,
    pub t: f64,
    pub front_face: bool,
}

impl HitRecord {
    pub fn set_face_normal(&mut self, ray: &Ray, outward_normal: Vec3) {
        self.front_face = ray.dir.dot(outward_normal) < 0.0;
        self.normal = if self.front_face { outward_normal } else { -outward_normal };
    }
}

#[derive(Clone)]
pub enum Material {
    Lambertian { albedo: Vec3 },
    Metal { albedo: Vec3, fuzz: f64 },
    Dielectric { ior: f64 },
    Emissive { color: Vec3, intensity: f64 },
}

fn random_unit_sphere() -> Vec3 {
    let mut rng = rand::thread_rng();
    loop {
        let v = Vec3::new(
            rng.gen_range(-1.0..1.0),
            rng.gen_range(-1.0..1.0),
            rng.gen_range(-1.0..1.0),
        );
        if v.length_sq() < 1.0 { return v.normalize(); }
    }
}

impl Material {
    pub fn scatter(&self, ray: &Ray, hit: &HitRecord) -> Option<(Vec3, Ray)> {
        match self {
            Material::Lambertian { albedo } => {
                let dir = hit.normal + random_unit_sphere();
                let dir = if dir.near_zero() { hit.normal } else { dir };
                Some((*albedo, Ray::new(hit.point, dir)))
            }
            Material::Metal { albedo, fuzz } => {
                let reflected = ray.dir.reflect(hit.normal);
                let dir = reflected + random_unit_sphere() * (*fuzz);
                if dir.dot(hit.normal) > 0.0 {
                    Some((*albedo, Ray::new(hit.point, dir)))
                } else {
                    None
                }
            }
            Material::Dielectric { ior } => {
                let ratio = if hit.front_face { 1.0 / ior } else { *ior };
                let cos_theta = (-ray.dir).dot(hit.normal).min(1.0);
                let sin_theta = (1.0 - cos_theta * cos_theta).sqrt();
                // Schlick approximation
                let r0 = ((1.0 - ratio) / (1.0 + ratio)).powi(2);
                let reflectance = r0 + (1.0 - r0) * (1.0 - cos_theta).powi(5);
                let dir = if ratio * sin_theta > 1.0 || rand::random::<f64>() < reflectance {
                    ray.dir.reflect(hit.normal)
                } else {
                    ray.dir.refract(hit.normal, ratio).unwrap_or_else(|| ray.dir.reflect(hit.normal))
                };
                Some((Vec3::new(1.0, 1.0, 1.0), Ray::new(hit.point, dir)))
            }
            Material::Emissive { .. } => None,
        }
    }

    pub fn emit(&self) -> Vec3 {
        match self {
            Material::Emissive { color, intensity } => *color * *intensity,
            _ => Vec3::ZERO,
        }
    }
}
