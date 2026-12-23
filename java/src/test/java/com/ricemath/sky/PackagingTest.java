package com.ricemath.sky;

import java.nio.file.Files;
import java.nio.file.Path;
import java.util.Set;
import java.util.regex.Pattern;
import javax.xml.XMLConstants;
import javax.xml.parsers.DocumentBuilderFactory;
import javax.xml.xpath.XPathFactory;

/** Offline checks for the dependency metadata shipped to Maven Central. */
public final class PackagingTest {
    private PackagingTest() {}

    /** Validate the POM and its version against the Rust package.
     * @param args optional POM path for rejection checks
     * @throws Exception if metadata is absent, invalid, or inconsistent
     */
    public static void main(String[] args) throws Exception {
        var factory = DocumentBuilderFactory.newInstance();
        factory.setFeature(XMLConstants.FEATURE_SECURE_PROCESSING, true);
        factory.setAttribute(XMLConstants.ACCESS_EXTERNAL_DTD, "");
        factory.setAttribute(XMLConstants.ACCESS_EXTERNAL_SCHEMA, "");
        var document = factory.newDocumentBuilder().parse(args.length == 0 ? "java/pom.xml" : args[0]);
        var xpath = XPathFactory.newInstance().newXPath();
        for (String field : new String[] {"modelVersion", "groupId", "artifactId", "version", "name",
                "description", "url", "developers/developer/name", "developers/developer/url",
                "scm/connection", "scm/developerConnection", "scm/url"}) {
            if (xpath.evaluate("/project/" + field, document).isBlank())
                throw new AssertionError("missing Maven field: " + field);
        }
        var version = Pattern.compile("(?m)^version = \"([^\"]+)\"")
            .matcher(Files.readString(Path.of("Cargo.toml")));
        if (!version.find() || !version.group(1).equals(xpath.evaluate("/project/version", document)))
            throw new AssertionError("Maven version differs from Cargo.toml");
        for (var field : new String[][] {{"groupId", "com.ricemath"}, {"artifactId", "ricemath-sky"},
                {"url", "https://ricemath.com"}, {"properties/maven.compiler.release", "22"}}) {
            if (!field[1].equals(xpath.evaluate("/project/" + field[0], document)))
                throw new AssertionError("incorrect Maven field: " + field[0]);
        }
        if (!Set.of("MIT", "Apache-2.0").equals(Set.of(
                xpath.evaluate("/project/licenses/license[1]/name", document),
                xpath.evaluate("/project/licenses/license[2]/name", document)))
                || !xpath.evaluate("count(/project/licenses/license)", document).equals("2"))
            throw new AssertionError("Maven requires both licences");
        if (!xpath.evaluate("count(//dependencies/dependency)", document).equals("0"))
            throw new AssertionError("Java runtime must have no dependency");
        for (String goal : new String[] {"jar-no-fork", "jar"}) {
            String artifact = goal.equals("jar") ? "maven-javadoc-plugin" : "maven-source-plugin";
            if (!xpath.evaluate("count(/project/build/plugins/plugin[artifactId='" + artifact
                    + "']/executions/execution/goals/goal[text()='" + goal + "'])", document).equals("1"))
                throw new AssertionError("missing Maven attachment: " + artifact);
        }
        System.out.println("packaging: Maven Central metadata and Cargo version passed");
    }
}
