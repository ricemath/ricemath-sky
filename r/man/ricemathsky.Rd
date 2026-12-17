\name{ricemathsky}
\alias{ricemathsky}
\alias{sky_version}
\alias{sky_try}
\title{Sun, Moon, time and sky coordinates}
\description{
Each function calls the C library of ricemath-sky and has the name of the Rust function.
Angles are in radians, times are Julian days, delta T is in seconds. A bad argument raises an
error of class \code{ricemath_sky_error} with the fields \code{status}, \code{kind}, \code{field}
and \code{reason}.
}
\usage{
sky_version()
sky_try(name, ...)
}
\arguments{
\item{name}{The name of a function of this package, as text.}
\item{...}{The numbers that the function takes.}
}
\value{
\code{sky_version} gives the version text. \code{sky_try} gives a list of \code{status},
\code{values}, \code{field} and \code{reason}, and never raises an error for a rejected input.
}
\examples{
sky_version()
}
