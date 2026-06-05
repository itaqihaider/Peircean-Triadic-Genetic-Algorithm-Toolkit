use rand::Rng;

#[derive(Clone, Debug)]
pub struct City {
    pub x: f32,
    pub y: f32,
    pub id: usize,
}

impl City {
    pub fn new(x: f32, y: f32, id: usize) -> Self {
        City { x, y, id }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DistanceMetric {
    Euclidean2D,
    Geo,
}

#[derive(Clone)]
pub struct TSPProblem {
    pub cities: Vec<City>,
    pub num_cities: usize,
    pub metric: DistanceMetric,
}

impl TSPProblem {

    pub fn new_random(num_cities: usize, rng: &mut impl Rng) -> Self {
        let mut cities = Vec::new();
        for i in 0..num_cities {
            let x = rng.gen_range(0.0..100.0);
            let y = rng.gen_range(0.0..100.0);
            cities.push(City::new(x, y, i));
        }
        TSPProblem {
            cities,
            num_cities,
            metric: DistanceMetric::Euclidean2D,
        }
    }


    pub fn new_predefined(cities: Vec<City>) -> Self {
        let num_cities = cities.len();
        TSPProblem { cities, num_cities, metric: DistanceMetric::Euclidean2D }
    }


    pub fn new_predefined_with_metric(cities: Vec<City>, metric: DistanceMetric) -> Self {
        let num_cities = cities.len();
        TSPProblem { cities, num_cities, metric }
    }


    pub fn distance(&self, city1_idx: usize, city2_idx: usize) -> f32 {
        match self.metric {
            DistanceMetric::Euclidean2D => {
                let c1 = &self.cities[city1_idx];
                let c2 = &self.cities[city2_idx];
                let dx = c1.x - c2.x;
                let dy = c1.y - c2.y;
                (dx * dx + dy * dy).sqrt()
            }
            DistanceMetric::Geo => {


                let rrr = 6378.388_f64;
                let (lat_i, lon_i) = self.to_geo_rad(city1_idx);
                let (lat_j, lon_j) = self.to_geo_rad(city2_idx);
                let q1 = (lon_i - lon_j).cos();
                let q2 = (lat_i - lat_j).cos();
                let q3 = (lat_i + lat_j).cos();
                let dij = (rrr
                    * (0.5_f64 * ((1.0_f64 + q1) * q2 - (1.0_f64 - q1) * q3))
                        .acos())
                    .round();
                dij as f32
            }
        }
    }


    pub fn calculate_tour_distance(&self, route: &[usize]) -> f32 {
        if route.len() < 2 {
            return 0.0;
        }

        let mut total_distance = 0.0;


        for i in 0..route.len() {
            let from = route[i];
            let to = route[(i + 1) % route.len()];
            total_distance += self.distance(from, to);
        }

        total_distance
    }


    pub fn get_city_coords(&self, city_idx: usize) -> (f32, f32) {
        let city = &self.cities[city_idx];
        (city.x, city.y)
    }

    fn to_geo_rad(&self, city_idx: usize) -> (f64, f64) {


        let city = &self.cities[city_idx];
        let conv = |val: f32| -> f64 {
            let deg = val.floor() as f64;
            let min = (val as f64) - deg;
            let angle = std::f64::consts::PI * (deg + 5.0_f64 * min / 3.0_f64) / 180.0_f64;
            angle
        };
        (conv(city.x), conv(city.y))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::thread_rng;

    #[test]
    fn test_distance_calculation() {
        let mut rng = thread_rng();
        let problem = TSPProblem::new_random(5, &mut rng);


        assert_eq!(problem.distance(0, 0), 0.0);


        let d1 = problem.distance(0, 1);
        let d2 = problem.distance(1, 0);
        assert!((d1 - d2).abs() < 1e-6);
    }

    #[test]
    fn test_tour_distance() {
        let cities = vec![
            City::new(0.0, 0.0, 0),
            City::new(1.0, 0.0, 1),
            City::new(1.0, 1.0, 2),
            City::new(0.0, 1.0, 3),
        ];
        let problem = TSPProblem::new_predefined(cities);


        let route = vec![0, 1, 2, 3];
        let distance = problem.calculate_tour_distance(&route);


        assert!((distance - 4.0).abs() < 1e-6);
    }
}
