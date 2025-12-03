///-------------------------------------------------------------------------------
///
/// This is your first task to get warmed up and see how useful traits can be.
/// 
/// Complete the implementation of methods in the Rectangle and Circle structs, 
/// then implement the Shape trait for both structs.
/// 
/// Tasks:
/// 1. Implement Rectangle struct methods (constructor, setters, getters)
/// 2. Implement Circle struct methods (constructor, setter, getter)  
/// 3. Implement the Shape trait for both Rectangle and Circle
/// 4. Handle validation errors properly using the Error enum
/// 
///-------------------------------------------------------------------------------

pub trait Shape {
    fn area(&self) -> f64;
    fn perimeter(&self) -> f64;
}

pub struct Rectangle {
    width: f64,
    height: f64,
}

pub struct Circle {
    radius: f64,
}

#[derive(Debug, PartialEq)]
pub enum Error {
    InvalidWidth,
    InvalidHeight,
    InvalidRadius,
}

// TODO: Implement constructor with setters and getters.
// 
// Width and height are considered invalid if they are negative. 
// All methods should return the corresponding error when invalid values are provided.
impl Rectangle {
    pub fn new(width: f64, height: f64) -> Result<Self, Error> {
        // todo!()
        if !(width >= 0.0) {
            Err(Error::InvalidWidth)
        } else if !(height >= 0.0) {
            Err(Error::InvalidHeight)
        } else {
            Ok(Self { width: width, height: height })
        }
    }
    pub fn set_width(&mut self, width: f64) -> Result<(), Error> {
        // todo!()
        if width >= 0.0 {
            self.width = width;
            Ok(())
        } else {
            Err(Error::InvalidWidth)
        }
    }
    pub fn set_height(&mut self, height: f64) -> Result<(), Error> {
        // todo!()
        if height >= 0.0 {
            self.height = height;
            Ok(())
        } else {
            Err(Error::InvalidHeight)
        }
    }
    pub fn get_width(&self) -> f64 {
        // todo!()
        self.width
    }
    pub fn get_height(&self) -> f64 {
        // todo!()
        self.height
    }
}

// TODO: Implement constructor with setter and getter.
// 
// The radius is considered invalid if it is negative. 
// All methods should return the corresponding error when invalid values are provided.
impl Circle {
    pub fn new(radius: f64) -> Result<Self, Error> {
        // todo!()
        if !(radius >= 0.0) {
            Err(Error::InvalidRadius)
        } else {
            Ok(Self { radius: radius })
        }
    }
    pub fn set_radius(&mut self, radius: f64) -> Result<(), Error> {
        // todo!()
        if radius >= 0.0 {
            self.radius = radius;
            Ok(())
        } else {
            Err(Error::InvalidRadius)
        }
    }
    pub fn get_radius(&self) -> f64 {
        // todo!()
        self.radius
    }
}

// TODO: Implement the Shape trait for both Rectangle and Circle structs.
// 
// Hint: Use std::f64::consts::PI to calculate the area and circumference of the circle.
impl Shape for Rectangle {
    /// Computes Area of given Rectangle
    fn area(&self) -> f64 {
        self.width * self.height
    }
    /// Computes Circumference of given Rectangle
    fn perimeter(&self) -> f64 {
        // TODO Calculate the circumference of the rectangle.
        (self.width * 2.0) + (self.height * 2.0)
    }
}

impl Shape for Circle {
    /// Computes Area of given Rectangle
    fn area(&self) -> f64 {
        std::f64::consts::PI * (self.radius * self.radius)
    }
    /// Computes Circumference of given Rectangle
    fn perimeter(&self) -> f64 {
        // TODO Calculate the circumference of the circle.
        2.0 * std::f64::consts::PI * self.radius
    }
}
