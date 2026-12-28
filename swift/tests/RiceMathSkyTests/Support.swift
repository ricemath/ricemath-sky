import Foundation

/// The root of the repository, found from the place of this file.
func repositoryRoot(file: String = #filePath) -> URL {
    var url = URL(fileURLWithPath: file)
    for _ in 0..<4 { url.deleteLastPathComponent() }
    return url
}
