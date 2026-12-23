package com.ricemath.padic;

import java.nio.file.Files;
import java.nio.file.Path;
import java.util.List;
import javax.xml.XMLConstants;
import javax.xml.parsers.DocumentBuilderFactory;
import javax.xml.xpath.XPathFactory;

/** Offline checks of the publication metadata and crate version. */
public final class PackagingTest {
    private PackagingTest() { }

    /** Checks the Maven Central metadata without Maven or downloads.
     * @param args unused
     */
    public static void main(String[] args) throws Exception {
        var factory = DocumentBuilderFactory.newInstance();
        factory.setFeature(XMLConstants.FEATURE_SECURE_PROCESSING, true);
        factory.setAttribute(XMLConstants.ACCESS_EXTERNAL_DTD, "");
        factory.setAttribute(XMLConstants.ACCESS_EXTERNAL_SCHEMA, "");
        var document = factory.newDocumentBuilder().parse(Path.of("java/pom.xml").toFile());
        var xpath = XPathFactory.newInstance().newXPath();
        for (String field : List.of("modelVersion", "groupId", "artifactId", "version", "name",
                "description", "url", "licenses/license/name", "licenses/license/url",
                "developers/developer/name", "developers/developer/id", "scm/connection",
                "scm/developerConnection", "scm/url")) {
            if (xpath.evaluate("/project/" + field, document).isBlank()) {
                throw new AssertionError("Missing Maven metadata: " + field);
            }
        }
        String cargo = Files.readString(Path.of("Cargo.toml"));
        String version = xpath.evaluate("/project/version", document);
        if (!cargo.contains("\nversion = \"" + version + "\"\n")
                || !xpath.evaluate("/project/groupId", document).equals("com.ricemath")
                || !xpath.evaluate("/project/artifactId", document).equals("ricemath-padic")
                || !xpath.evaluate("count(/project/dependencies/dependency)", document).equals("0")
                || !xpath.evaluate("count(/project/licenses/license)", document).equals("2")) {
            throw new AssertionError("Maven coordinates, licences, dependencies or version differ");
        }
        for (String plugin : List.of("maven-source-plugin", "maven-javadoc-plugin")) {
            if (!xpath.evaluate("/project/build/plugins/plugin[artifactId='" + plugin + "']/version", document)
                    .matches("[0-9].*")) { throw new AssertionError("Missing pinned plugin: " + plugin); }
        }
        System.out.println("Java Maven Central metadata and Cargo version: PASS");
    }
}
