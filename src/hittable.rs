use crate::vec3::Vec3;
use crate::ray::Ray;
use crate::material::{HitRecord, Material};

pub trait Hittable: Send + Sync {
    fn hit(&self, ray: &Ray, t_min: f64, t_max: f64) -> Option<(HitRecord, &Material)>;
}

pub struct Sphere {
    pub center: Vec3,
    pub radius: f64,
    pub material: Material,
}

impl Hittable for Sphere {
    fn hit(&self, ray: &Ray, t_min: f64, t_max: f64) -> Option<(HitRecord, &Material)> {
        let oc = ray.origin - self.center;
        let a = ray.dir.length_sq();
        let half_b = oc.dot(ray.dir);
        let c = oc.length_sq() - self.radius * self.radius;
        let discriminant = half_b * half_b - a * c;

        if discriminant < 0.0 { return None; }
        let sqrtd = discriminant.sqrt();

        let t = {
            let t1 = (-half_b - sqrtd) / a;
            let t2 = (-half_b + sqrtd) / a;
            if t1 >= t_min && t1 <= t_max { t1 }
            else if t2 >= t_min && t2 <= t_max { t2 }
            else { return None; }
        };

        let point = ray.at(t);
        let outward_normal = (point - self.center) / self.radius;
        let mut rec = HitRecord { point, normal: outward_normal, t, front_face: true };
        rec.set_face_normal(ray, outward_normal);
        Some((rec, &self.material))
    }
}

pub struct World(pub Vec<Box<dyn Hittable>>);

impl Hittable for World {
    fn hit(&self, ray: &Ray, t_min: f64, t_max: f64) -> Option<(HitRecord, &Material)> {
        let mut closest = t_max;
        let mut result = None;
        for obj in &self.0 {
            if let Some((rec, mat)) = obj.hit(ray, t_min, closest) {
                closest = rec.t;
                result = Some((rec, mat));
            }
        }
        result
    }
}
