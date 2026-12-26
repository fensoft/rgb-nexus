impl Kernel {
    fn scene(&self, c: &mut Canvas, index: usize, p: Palette, bands: &Bands) {
        let [a, b, d] = p;
        let &Bands {
            low,
            mid,
            high,
            hit,
        } = bands;
        let u = self.time * 0.1;
        let pulse = low * 0.65 + hit * 0.55;
        let side = [-1., 1.];
        let spec = &self.spectrum;
        match index {
            0 => {
                // House
                for i in 0..24 {
                    let q = i as f64 * TAU / 24. + u * 0.48;
                    let r = 30. + 22. * pulse;
                    let s = 76. + 26. * (q * 3. - u).sin() + 40. * spec[i];
                    let blade: [_; 11] = std::array::from_fn(|j| {
                        let f = j as f64 / 10.;
                        let angle = q + f * f * (0.68 + mid * 0.4);
                        let l = r + (s - r) * f;
                        (160. + 1.46 * l * angle.cos(), 100. + l * angle.sin())
                    });
                    path(c, p[i % 3], 0.65 + 0.32 * spec[i], 5. + high * 3., &blade);
                    dot(c, blade[10].0, blade[10].1, 3., d, 0.6);
                }
                oval(
                    c,
                    160.,
                    100.,
                    34. + 32. * pulse,
                    23. + 22. * pulse,
                    0.,
                    a,
                    0.95,
                    6.,
                );
            }
            1 => {
                for i in 0..10 {
                    // Techno
                    let z = ((i as f64 + u * 2.) % 10.) / 10.;
                    let w = 8. + 220. * z * z;
                    let (h, k) = (w * 0.69, w * 0.28);
                    let (x, y) = (160. + u.sin() * 28. * (1. - z), 100. + mid * 24. * (1. - z));
                    path(
                        c,
                        if i % 4 == 0 { d } else { a },
                        z + 0.2,
                        3. + 6. * z * pulse,
                        &[
                            (x - w + k, y - h),
                            (x + w - k, y - h),
                            (x + w, y - h + k),
                            (x + w, y + h - k),
                            (x + w - k, y + h),
                            (x - w + k, y + h),
                            (x - w, y + h - k),
                            (x - w, y - h + k),
                            (x - w + k, y - h),
                        ],
                    );
                    rect(c, x - w, y - h * 0.35, 6., h * 0.7, b, 0.4 + high);
                }
            }
            2 => {
                // Trance
                for i in 0..22 {
                    for s in side {
                        let x = 160. + s * (7. + i as f64 * 8.);
                        let y = 25. + 55. * (1. + (i as f64 * 0.28 - u).sin()) + 30. * mid;
                        path(
                            c,
                            if i % 3 != 0 { a } else { b },
                            0.24 + spec[i] * 0.42,
                            5.,
                            &[(x, 212.), (x, y), (160. + s * i as f64 * 4., y * 0.4 - 22.)],
                        );
                    }
                }
                glow(c, 160., 120. - 60. * mid, 75., d, 0.5 + pulse);
                dot(c, 160., 120. - 60. * mid, 9. + 10. * high, d, 1.);
            }
            3 => {
                for r in 0..6 {
                    for i in 0..8 {
                        // Drum and bass
                        let s = side[r % 2];
                        let x = ((i as f64 * 52. + u * (98. + r as f64 * 14.)) % 416. - 48.) * s
                            + if s == 1. { 0. } else { 320. };
                        let y = 17. + r as f64 * 33.;
                        path(
                            c,
                            p[(r + i) % 3],
                            0.28 + 0.65 * spec[r * 4 + i % 4] + 0.16 * ((i + r) as f64 + u).sin(),
                            6. + 6. * pulse,
                            &[(x - 18. * s, y - 11.), (x, y), (x - 18. * s, y + 11.)],
                        );
                    }
                }
            }
            4 => {
                for i in 0..14 {
                    for s in side {
                        // Dubstep
                        let x = i as f64 * 25. + if s > 0. { 0. } else { -12. };
                        let y = 100.
                            + s * (58. - 29. * pulse + 20. * (i as f64 * 0.8 + u * 4.).sin()
                                - 18. * mid)
                                .max(4.);
                        path(
                            c,
                            if s > 0. { a } else { b },
                            0.8,
                            0.,
                            &[
                                (x, 100. + s * 110.),
                                (x + 12., y),
                                (x + 24., 100. + s * 110.),
                            ],
                        );
                        dot(c, x + 12., y, 3. + high * 3., d, 1.);
                    }
                }
            }
            5 => {
                // Hardstyle
                for i in 0..32 {
                    let q = TAU * i as f64 / 32. + mid * 0.28;
                    let z = (i as f64 * 0.382 + u * 0.56) % 1.;
                    let r = 26. + z * 104. + hit * 45.;
                    path(
                        c,
                        if i % 2 != 0 { a } else { b },
                        1. - z,
                        4. + high * 4.,
                        &[
                            (160. + 1.6 * r * q.cos(), 100. + r * q.sin()),
                            (160. + 1.6 * r * 1.35 * q.cos(), 100. + r * 1.35 * q.sin()),
                        ],
                    );
                }
                let mut r = 15. + 28. * pulse;
                while r < 80. {
                    path(
                        c,
                        d,
                        0.7,
                        4.,
                        &[
                            (160. - r, 100.),
                            (160., 100. - r),
                            (160. + r, 100.),
                            (160., 100. + r),
                            (160. - r, 100.),
                        ],
                    );
                    r += 22.;
                }
            }
            6 => {
                for s in side {
                    // Hip hop
                    let x = 160. + s * 80.;
                    for i in 0..7 {
                        let q = u * 5. - i as f64;
                        let r = 22. + i as f64 * 9. + low * 9. + hit * 7. + 4. * q.sin();
                        oval(
                            c,
                            x,
                            100.,
                            r,
                            r,
                            0.,
                            if i % 3 != 0 { b } else { a },
                            0.42 + 0.32 * q.cos(),
                            5.,
                        );
                    }
                    dot(c, x, 100., 15. + 12. * pulse, a, 1.);
                    for i in 0..12 {
                        let q = i as f64 * TAU / 12. + s * u * 0.3;
                        dot(
                            c,
                            x + 73. * q.cos(),
                            100. + 73. * q.sin(),
                            3. + 5. * spec[i + if s > 0. { 12 } else { 0 }],
                            d,
                            0.75,
                        );
                    }
                }
            }
            7 => {
                for i in 0..22 {
                    // Trap
                    let y = (i as f64 * 93. + u * (65. + (i % 5) as f64 * 21.)) % 300. - 48.;
                    let x = 7. + i as f64 * 14.55;
                    path(
                        c,
                        if i % 2 != 0 { b } else { d },
                        0.7,
                        5.,
                        &[(x, y), (x, y - 22. - high * 48.)],
                    );
                    dot(c, x, y, 4. + high * 3., d, 1.);
                    rect(
                        c,
                        x - 5.,
                        200.,
                        10.,
                        -16. - 50. * pulse - 24. * spec[i],
                        a,
                        0.86,
                    );
                }
            }
            8 => {
                for i in 0..16 {
                    // Phonk
                    let points: [_; 51] = std::array::from_fn(|j| {
                        let z = j as f64 / 50.;
                        let x = 160.
                            + (z * 6. - u).sin() * 94. * (1. - z * 0.6)
                            + (i as f64 - 7.5) * (3. + z * 17.);
                        (x, z * 215. - 5. + 8. * (u + i as f64 * 0.2).sin())
                    });
                    path(
                        c,
                        if i % 7 == 0 {
                            d
                        } else if i < 8 {
                            a
                        } else {
                            b
                        },
                        0.36 + 0.5 * spec[i],
                        4. + pulse * 5.,
                        &points,
                    );
                    let (x, y) = points[(50. * ((i as f64 * 0.39 + u * 0.65) % 1.)) as usize];
                    dot(c, x, y, 4. + high * 2., d, 1.);
                }
            }
            9 => {
                for i in 0..10 {
                    for j in 0..6 {
                        // Reggaeton
                        let wave = (i as f64 * 0.84 - j as f64 * 1.4 - u * 4.).sin();
                        let alpha = 0.12
                            + 0.55 * wave.max(0.)
                            + 0.3 * spec[i + j * 2]
                            + if i == self.phase % 10 { hit } else { 0. };
                        rect(
                            c,
                            i as f64 * 34. - 10. + (j % 2) as f64 * 14.,
                            j as f64 * 34. + 3.,
                            28.,
                            26.,
                            p[(i + 2 * j) % 3],
                            alpha,
                        );
                    }
                }
            }
            10 => {
                // Afrobeats
                for j in 0..6 {
                    for s in side {
                        let points: [_; 85] = std::array::from_fn(|k| {
                            let x = k as f64 * 4. - 8.;
                            (
                                x,
                                100. + s
                                    * (26. + j as f64 * 12. + high * 14.)
                                    * (x * 0.036 + u * 2. + j as f64 * 0.24).sin(),
                            )
                        });
                        path(
                            c,
                            if s > 0. { a } else { d },
                            0.45 + 0.25 * mid,
                            5. + 3. * spec[j],
                            &points,
                        );
                    }
                }
                dot(c, 160., 100., 22. + pulse * 19., b, 1.);
            }
            11 => {
                for i in 0..8 {
                    for j in 0..5 {
                        // Funk
                        let q = (i + j) as f64 * PI / 2. + u + mid * 0.7;
                        c.begin();
                        c.arc(
                            20. + i as f64 * 40.,
                            20. + j as f64 * 40.,
                            12. + 5. * pulse,
                            q,
                            q + PI * 1.45,
                        );
                        paint(c, p[(i + j * 2) % 3], 0.54 + 0.4 * spec[i * 3 + j % 3], 8.);
                    }
                }
            }
            12 => {
                for i in 0..7 {
                    // Rock
                    let x = 14. + i as f64 * 49.;
                    let target = x + (u * 1.5 + i as f64).sin() * 115.;
                    let w = 19. + mid * 25.;
                    path(
                        c,
                        p[i % 3],
                        0.22 + spec[i] * 0.32,
                        0.,
                        &[
                            (x - 6., 0.),
                            (x + 6., 0.),
                            (target + w, 210.),
                            (target - w, 210.),
                        ],
                    );
                    dot(c, x, 9., 6. + high * 5., d, 1.);
                    glow(c, target, 200., 62., a, 0.4 + pulse);
                }
            }
            13 => {
                // Metal
                let (mut x, mut y) = (-5., 100.);
                for i in 0..24 {
                    let nx = x + 14.;
                    let ny = 100.
                        + (i as f64 * 14. + u * 5.).sin() * (18. + 34. * mid)
                        + (i as f64 + u).sin() * 18.;
                    let s = side[i % 2];
                    path(
                        c,
                        if i % 3 != 0 { a } else { b },
                        0.85,
                        6. + high * 6.,
                        &[(x, y), (x - 13., y + 45. * s), (x + 20., y + 115. * s)],
                    );
                    path(c, d, 0.9, 4. + 10. * pulse, &[(x, y), (nx, ny)]);
                    glow(c, x, y, 38., a, 0.5);
                    (x, y) = (nx, ny);
                }
            }
            14 => {
                for i in 0..12 {
                    // Punk
                    let x = i as f64 * 33. - 54.;
                    let y = 100. + (i as f64 * 2.7 + u * 5.).sin() * 45.;
                    for s in side {
                        let tip = y + s * (19. + high * 13.);
                        path(
                            c,
                            p[(i + usize::from(s > 0.)) % 3],
                            0.43 + 0.4 * spec[i] + hit * 0.25,
                            0.,
                            &[
                                (x, 100. + s * 110.),
                                (x + 24., 100. + s * 110.),
                                (x + 68., tip),
                                (x + 52., tip + 17. * s),
                                (x + 40., tip - 5. * s),
                            ],
                        );
                    }
                }
            }
            15 => {
                for i in 0..24 {
                    // Pop
                    let q = u + i as f64 * TAU / 24.;
                    let (x, y) = (160. + 123. * q.sin(), 100. + 70. * (2. * q).sin());
                    let r = 6. + 9. * (1. + q.cos()) + 8. * spec[i];
                    glow(c, x, y, 32., p[i % 3], 0.38);
                    oval(c, x, y, r, r, 0., p[i % 3], 0.86, 3. + pulse * 5.);
                    oval(c, x - r * 0.35, y - r * 0.35, 3., 3., 0., d, 0.84, 0.);
                }
            }
            16 => {
                for j in -5..=5 {
                    // Disco
                    let w = (90. + mid * 22.) * (1. - (j * j) as f64 / 31.).sqrt();
                    for i in 0..12 {
                        let q = (i as f64 * PI / 6. + u) % TAU;
                        if q > PI {
                            continue;
                        }
                        let (x, y) = (160. + w * q.cos(), 100. + j as f64 * 16.);
                        rect(
                            c,
                            x - 12. * q.sin(),
                            y - 6.,
                            24. * q.sin() + 3.,
                            13.,
                            p[((i + j + 6) % 3) as usize],
                            0.24 + 0.52 * q.sin() + high * 0.3,
                        );
                        if i % 4 == 0 {
                            path(
                                c,
                                b,
                                0.18 + 0.18 * pulse,
                                6.,
                                &[(x, y), (160. + (x - 160.) * 3., 100. + j as f64 * 42.)],
                            );
                        }
                    }
                }
            }
            17 => {
                for s in side {
                    for i in 0..15 {
                        // Latin
                        let x = 160. + 120. * s;
                        let q = -PI / 2.
                            - s * i as f64 * (0.085 + 0.018 * (u * 3.).sin() + 0.012 * mid);
                        let r = 156. + 26. * spec[i];
                        let (tx, ty) = (x + r * q.cos(), 191. + r * q.sin());
                        path(
                            c,
                            if i % 2 != 0 { a } else { b },
                            0.65,
                            0.,
                            &[
                                (x, 191.),
                                (tx, ty),
                                (
                                    x + r * (q - 0.07 * s).cos(),
                                    191. + r * (q - 0.07 * s).sin(),
                                ),
                            ],
                        );
                        dot(c, tx, ty, 4. + 4. * pulse, d, 1.);
                    }
                }
            }
            18 => {
                for i in 0..9 {
                    // Jazz
                    let x = 16. + i as f64 * 36.;
                    let y = 102. + (u * 2. + i as f64 * 0.9).sin() * 57. - 29. * spec[i];
                    path(
                        c,
                        a,
                        0.7,
                        7.,
                        &[(x - 16., 210.), (x - 16., y + 25.), (x, y)],
                    );
                    oval(c, x, y, 20. + 6. * mid, 10., -0.58, b, 0.85, 4.);
                    dot(c, x, y, 5. + 5. * pulse, d, 1.);
                    dot(
                        c,
                        x + 10. * (i as f64 + u).sin(),
                        y - 22. - (i as f64 * 35. + u * 26.) % 84.,
                        4. + high * 3.,
                        d,
                        0.75,
                    );
                }
            }
            19 => {
                for i in 0..30 {
                    // Soul
                    let q = i as f64 * 0.5 + u * 1.4;
                    let line: [_; 46] = std::array::from_fn(|j| {
                        let y = j as f64 * 5. - 10.;
                        (
                            i as f64 * 13. - 30.
                                + 26. * (q + y * 0.034).sin()
                                + mid * 24. * (y * 0.05 + u).cos(),
                            y,
                        )
                    });
                    path(
                        c,
                        if i % 5 == 0 {
                            d
                        } else if i % 2 != 0 {
                            a
                        } else {
                            b
                        },
                        0.36 + 0.28 * q.cos() + 0.3 * spec[i % 24],
                        7. + 4. * pulse,
                        &line,
                    );
                }
            }
            20 => {
                for i in 0..12 {
                    // Lo-fi
                    let roof = 55. + 48. * (i as f64 * 8. + u * 0.3).sin();
                    rect(
                        c,
                        i as f64 * 28. - 6.,
                        roof,
                        26.,
                        200.,
                        a,
                        0.35 + 0.32 * low,
                    );
                    let mut y = roof + 6.;
                    while y < 200. {
                        rect(
                            c,
                            i as f64 * 28.,
                            y,
                            12.,
                            10.,
                            if i % 3 != 0 { b } else { d },
                            0.38 + 0.32 * (u + y * i as f64).sin() + mid * 0.25,
                        );
                        y += 21.;
                    }
                    let x = (i as f64 * 73. + u * 4.) % 324.;
                    let y = (i as f64 * 87. + u * 52.) % 244. - 20.;
                    path(c, d, 0.48, 3., &[(x, y), (x + 7., y - 28.)]);
                    dot(c, x, y, 3. + 3. * high, d, 1.);
                }
            }
            21 => {
                for i in 0..24 {
                    // Classical
                    let x = i as f64 * 14.;
                    let y = 44. + 32. * (i as f64 * 0.29 + u).cos();
                    let amp = spec[i];
                    let line: [_; 17] = std::array::from_fn(|j| {
                        (
                            x + (j as f64 * PI / 16.).sin()
                                * (6. + amp * 25.)
                                * (i as f64 + u * 5.).cos(),
                            y + j as f64 * (199. - y) / 16.,
                        )
                    });
                    path(
                        c,
                        if i % 4 != 0 { a } else { b },
                        0.5 + amp * 0.45,
                        3. + 3. * amp,
                        &line,
                    );
                    dot(c, x, y, 4. + amp * 6., d, 1.);
                    if i > 0 {
                        path(
                            c,
                            b,
                            0.65,
                            5.,
                            &[
                                (x - 14., 44. + 32. * ((i - 1) as f64 * 0.29 + u).cos()),
                                (x, y),
                            ],
                        );
                    }
                }
            }
            22 => {
                // Ambient
                for i in 0..18 {
                    let q = i as f64 * TAU / 18. + u * 0.4;
                    let r = 51. + 18. * (q * 3. + u).sin() + mid * 14.;
                    oval(
                        c,
                        160. + r * q.cos() * 1.45,
                        100. + r * q.sin(),
                        52. + low * 19.,
                        14. + high * 12.,
                        q + 0.4,
                        p[i % 3],
                        0.16 + 0.1 * (i as f64 + u).sin() + 0.14 * spec[i],
                        0.,
                    );
                }
                glow(c, 160., 100., 80., b, 0.6);
            }
            _ => {
                // Cinematic
                let (x, y, r) = (
                    160. + (u * 0.7).sin() * 42.,
                    103. + u.cos() * 19.,
                    66. + 14. * pulse,
                );
                glow(c, x, y, 155., b, 0.88);
                for i in 0..24 {
                    let q = i as f64 * TAU / 24. + u * 0.2;
                    glow(
                        c,
                        x + r * q.cos(),
                        y + r * q.sin(),
                        30. + 40. * spec[i],
                        if i % 4 != 0 { a } else { d },
                        0.38 + 0.25 * (q * 3. + u).sin(),
                    );
                }
                let blend = std::mem::replace(&mut c.op, "source-over".into());
                oval(c, x, y, r - 3., r - 3., 0., "#000000", 1., 0.);
                c.op = blend;
                let edge = y - r * 0.8;
                dot(c, x + r * 0.6, edge, 7. + 9. * high, d, 1.);
                rect(c, 0., edge - 2., 320., 4., d, 0.26 + mid * 0.4);
            }
        }
    }
}
