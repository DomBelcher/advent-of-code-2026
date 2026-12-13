use crate::region::Region;

pub struct RegionBuilder<'a> {
    region_data: Vec<Vec<&'a str>>,
}

impl<'a> RegionBuilder<'a> {
    pub fn build(&self) -> Result<Vec<Region>, ()> {
        return self
            .region_data
            .iter()
            .map(|data| Region::try_from(data))
            .collect();
    }
}

impl<'a, I: Iterator<Item = &'a str>> From<I> for RegionBuilder<'a> {
    fn from(lines: I) -> Self {
        let mut region_data = vec![];
        let mut current_region_data = vec![];
        for line in lines {
            if line.is_empty() {
                region_data.push(current_region_data);
                current_region_data = vec![];
            } else {
                current_region_data.push(line)
            }
        }
        if current_region_data.len() > 0 {
            region_data.push(current_region_data);
        }
        return RegionBuilder { region_data };
    }
}
