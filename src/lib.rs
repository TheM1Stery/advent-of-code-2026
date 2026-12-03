use std::error::Error;

use crate::day1::DayOne;

mod day1;

#[derive(clap::ValueEnum, Clone, Copy, Debug)]
pub enum Part {
    One,
    Two,
}

trait Solution {
    fn solve(&self, part: Part) -> String;
}

enum Day {
    DayOne(DayOne),
}

impl Solution for Day {
    fn solve(&self, part: Part) -> String {
        match self {
            Day::DayOne(day_one) => day_one.solve(part),
        }
    }
}

pub struct AdventOfCode {
    days: Vec<Day>,
}

impl AdventOfCode {
    pub fn new() -> AdventOfCode {
        AdventOfCode {
            days: register_days(),
        }
    }

    pub fn calculate(&self, day: usize, part: Part) -> Result<String, Box<dyn Error>> {
        let day = day.checked_sub(1).ok_or("invalid day passed")?;

        if day >= self.days.len() {
            Err("provided days value larger than supported days")?;
        }

        Ok(self.days[day].solve(part))
    }
}

impl Default for AdventOfCode {
    fn default() -> Self {
        Self::new()
    }
}

fn register_days() -> Vec<Day> {
    vec![Day::DayOne(DayOne)]
}
