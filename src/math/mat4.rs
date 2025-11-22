use super::Vec3;

#[derive(Debug, Clone, Copy)]
pub struct Mat4 {
    pub data: [f32; 16],
}

impl Mat4 {
    pub fn identity() -> Self {
        Mat4 {
            data: [
                1.0, 0.0, 0.0, 0.0,
                0.0, 1.0, 0.0, 0.0,
                0.0, 0.0, 1.0, 0.0,
                0.0, 0.0, 0.0, 1.0,
            ],
        }
    }

    pub fn perspective(fov_radians: f32, aspect: f32, near: f32, far: f32) -> Self {
        let f = 1.0 / (fov_radians / 2.0).tan();
        let nf = 1.0 / (near - far);

        Mat4 {
            data: [
                f / aspect, 0.0, 0.0, 0.0,
                0.0, f, 0.0, 0.0,
                0.0, 0.0, (far + near) * nf, -1.0,
                0.0, 0.0, 2.0 * far * near * nf, 0.0,
            ],
        }
    }

    pub fn look_at(eye: &Vec3, target: &Vec3, up: &Vec3) -> Self {
        let z = (*eye - *target).normalize();
        let x = up.cross(&z).normalize();
        let y = z.cross(&x);

        Mat4 {
            data: [
                x.x, y.x, z.x, 0.0,
                x.y, y.y, z.y, 0.0,
                x.z, y.z, z.z, 0.0,
                -x.dot(eye), -y.dot(eye), -z.dot(eye), 1.0,
            ],
        }
    }

    pub fn translation(v: &Vec3) -> Self {
        Mat4 {
            data: [
                1.0, 0.0, 0.0, 0.0,
                0.0, 1.0, 0.0, 0.0,
                0.0, 0.0, 1.0, 0.0,
                v.x, v.y, v.z, 1.0,
            ],
        }
    }

    pub fn scale(s: &Vec3) -> Self {
        Mat4 {
            data: [
                s.x, 0.0, 0.0, 0.0,
                0.0, s.y, 0.0, 0.0,
                0.0, 0.0, s.z, 0.0,
                0.0, 0.0, 0.0, 1.0,
            ],
        }
    }

    pub fn rotation_x(angle: f32) -> Self {
        let c = angle.cos();
        let s = angle.sin();
        Mat4 {
            data: [
                1.0, 0.0, 0.0, 0.0,
                0.0, c, s, 0.0,
                0.0, -s, c, 0.0,
                0.0, 0.0, 0.0, 1.0,
            ],
        }
    }

    pub fn rotation_y(angle: f32) -> Self {
        let c = angle.cos();
        let s = angle.sin();
        Mat4 {
            data: [
                c, 0.0, -s, 0.0,
                0.0, 1.0, 0.0, 0.0,
                s, 0.0, c, 0.0,
                0.0, 0.0, 0.0, 1.0,
            ],
        }
    }

    pub fn rotation_z(angle: f32) -> Self {
        let c = angle.cos();
        let s = angle.sin();
        Mat4 {
            data: [
                c, s, 0.0, 0.0,
                -s, c, 0.0, 0.0,
                0.0, 0.0, 1.0, 0.0,
                0.0, 0.0, 0.0, 1.0,
            ],
        }
    }

    pub fn rotation_axis(axis: &Vec3, angle: f32) -> Self {
        let c = angle.cos();
        let s = angle.sin();
        let t = 1.0 - c;
        let n = axis.normalize();
        let (x, y, z) = (n.x, n.y, n.z);

        Mat4 {
            data: [
                t * x * x + c,     t * x * y + s * z, t * x * z - s * y, 0.0,
                t * x * y - s * z, t * y * y + c,     t * y * z + s * x, 0.0,
                t * x * z + s * y, t * y * z - s * x, t * z * z + c,     0.0,
                0.0,               0.0,               0.0,               1.0,
            ],
        }
    }

    pub fn multiply(&self, other: &Mat4) -> Mat4 {
        let a = &self.data;
        let b = &other.data;
        let mut out = [0.0f32; 16];

        for i in 0..4 {
            for j in 0..4 {
                out[i * 4 + j] =
                    a[i * 4 + 0] * b[0 * 4 + j] +
                    a[i * 4 + 1] * b[1 * 4 + j] +
                    a[i * 4 + 2] * b[2 * 4 + j] +
                    a[i * 4 + 3] * b[3 * 4 + j];
            }
        }

        Mat4 { data: out }
    }

    pub fn transform_point(&self, p: &Vec3) -> Vec3 {
        let d = &self.data;
        let w = d[3] * p.x + d[7] * p.y + d[11] * p.z + d[15];
        Vec3 {
            x: (d[0] * p.x + d[4] * p.y + d[8] * p.z + d[12]) / w,
            y: (d[1] * p.x + d[5] * p.y + d[9] * p.z + d[13]) / w,
            z: (d[2] * p.x + d[6] * p.y + d[10] * p.z + d[14]) / w,
        }
    }

    pub fn transform_direction(&self, v: &Vec3) -> Vec3 {
        let d = &self.data;
        Vec3 {
            x: d[0] * v.x + d[4] * v.y + d[8] * v.z,
            y: d[1] * v.x + d[5] * v.y + d[9] * v.z,
            z: d[2] * v.x + d[6] * v.y + d[10] * v.z,
        }
    }

    pub fn as_slice(&self) -> &[f32; 16] {
        &self.data
    }
}
