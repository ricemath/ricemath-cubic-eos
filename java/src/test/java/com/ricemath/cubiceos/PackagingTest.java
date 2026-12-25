package com.ricemath.cubiceos;

import java.io.StringReader;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.List;
import java.util.regex.Pattern;
import javax.xml.XMLConstants;
import javax.xml.parsers.DocumentBuilderFactory;
import org.w3c.dom.Element;
import org.xml.sax.InputSource;

/** Given Maven metadata and workflows, checks the offline packaging contract. */
public final class PackagingTest {
    private PackagingTest() {}

    private static String child(Element element, String name) {
        for (var node = element.getFirstChild(); node != null; node = node.getNextSibling()) {
            if (node instanceof Element item && item.getLocalName().equals(name)) {
                return item.getTextContent().trim();
            }
        }
        throw new AssertionError("missing POM field " + name);
    }

    private static void pom(String xml, String version) throws Exception {
        var factory = DocumentBuilderFactory.newInstance();
        factory.setNamespaceAware(true);
        factory.setFeature(XMLConstants.FEATURE_SECURE_PROCESSING, true);
        factory.setAttribute(XMLConstants.ACCESS_EXTERNAL_DTD, "");
        factory.setAttribute(XMLConstants.ACCESS_EXTERNAL_SCHEMA, "");
        var doc = factory.newDocumentBuilder().parse(new InputSource(new StringReader(xml)));
        var root = doc.getDocumentElement();
        ErrorTest.check(root.getNamespaceURI().equals("http://maven.apache.org/POM/4.0.0"), "POM namespace");
        ErrorTest.check(child(root, "groupId").equals("com.ricemath"), "groupId");
        ErrorTest.check(child(root, "artifactId").equals("ricemath-cubic-eos"), "artifactId");
        ErrorTest.check(child(root, "version").equals(version), "Cargo/POM version mismatch");
        for (String name : List.of("modelVersion", "name", "description", "url", "licenses", "developers", "scm")) {
            ErrorTest.check(!child(root, name).isBlank(), "empty POM field " + name);
        }
        ErrorTest.check(child(root, "url").equals("https://ricemath.com"), "project URL");
        for (String name : List.of("MIT", "Apache-2.0", "maven-source-plugin", "maven-javadoc-plugin", "jar-no-fork")) {
            ErrorTest.check(xml.contains(">" + name + "<"), "missing " + name);
        }
        ErrorTest.check(doc.getElementsByTagNameNS("*", "dependency").getLength() == 0, "no dependency");
        var scm = (Element) doc.getElementsByTagNameNS("*", "scm").item(0);
        for (String name : List.of("connection", "developerConnection", "url")) {
            ErrorTest.check(!child(scm, name).isBlank(), "SCM " + name);
        }
        for (String kind : List.of("license", "developer")) {
            var entries = doc.getElementsByTagNameNS("*", kind);
            ErrorTest.check(entries.getLength() >= (kind.equals("license") ? 2 : 1), kind);
            for (int i = 0; i < entries.getLength(); i++) {
                var entry = (Element) entries.item(i);
                ErrorTest.check(!child(entry, "name").isBlank() && !child(entry, "url").isBlank(), kind + " details");
            }
        }
    }

    private static List<String> matrix(String workflow) {
        return workflow.lines().map(String::strip)
                .filter(line -> line.startsWith("- target:") || line.startsWith("os:")).toList();
    }

    private static void workflow(String yaml, String cRelease) {
        ErrorTest.check(yaml.contains("tags: ['v*']") && yaml.contains("workflow_dispatch:"), "tag/manual triggers");
        String publish = yaml.substring(yaml.indexOf("\n  publish:"));
        ErrorTest.check(publish.contains("if: github.event_name == 'push' && startsWith(github.ref, 'refs/tags/v')"), "publish guard");
        ErrorTest.check(publish.contains("environment: maven-central"), "publish environment");
        ErrorTest.check(publish.contains("needs: replay"), "publish waits for replay");
        ErrorTest.check(!yaml.substring(0, yaml.indexOf("\n  publish:")).contains("secrets."), "secrets confined to publish");
        for (String line : yaml.lines().toList()) {
            if (line.strip().startsWith("- uses:") || line.strip().startsWith("uses:")) {
                ErrorTest.check(line.matches("\\s*(?:- )?uses: [\\w-]+/[\\w.-]+@[0-9a-f]{40} # .+"), "action pin: " + line);
                ErrorTest.check(!line.contains("ricemath/"), "no external reusable workflow");
            }
        }
        // The C release also builds Windows ARM64 and fixed-level archives; Java ships only the baseline platforms.
        List<String> javaMatrix = matrix(yaml);
        List<String> cMatrix = matrix(cRelease);
        ErrorTest.check(cMatrix.containsAll(javaMatrix), "real-runner platforms are a subset of the C archives");
        ErrorTest.check(javaMatrix.size() == 10 && javaMatrix.stream().distinct().count() == 10, "five baseline platforms");
        for (String required : List.of("MAVEN_CENTRAL_USERNAME", "MAVEN_CENTRAL_PASSWORD", "MAVEN_GPG_KEY",
                "MAVEN_GPG_PASSPHRASE", "Missing Maven Central secrets", "already on Maven Central", "mvn -B -ntp -Pcentral")) {
            ErrorTest.check(publish.contains(required), "publish contract " + required);
        }
    }

    public static void main(String[] args) throws Exception {
        var match = Pattern.compile("(?m)^version = \"([^\"]+)\"").matcher(Files.readString(Path.of("Cargo.toml")));
        ErrorTest.check(match.find(), "Cargo version");
        String version = match.group(1);
        String xml = Files.readString(Path.of("java/pom.xml"));
        pom(xml, version);
        String yaml = Files.readString(Path.of(".github/workflows/maven.yml"));
        String cRelease = Files.readString(Path.of(".github/workflows/c-release.yml"));
        workflow(yaml, cRelease);
        List<String> brokenPoms = List.of(xml.replace("<version>" + version + "</version>", "<version>0.0.0</version>"),
                xml.replace("<licenses>", "<omitted>").replace("</licenses>", "</omitted>"));
        for (String broken : brokenPoms) {
            boolean rejected = false;
            try { pom(broken, version); } catch (AssertionError e) { rejected = true; }
            ErrorTest.check(rejected, "invalid POM must be rejected");
        }
        for (String broken : List.of(yaml.replace("if: github.event_name == 'push' &&", "if: true ||"),
                yaml.replace("@3d3c42e5aac5ba805825da76410c181273ba90b1", "@main"))) {
            boolean rejected = false;
            try { workflow(broken, cRelease); } catch (AssertionError e) { rejected = true; }
            ErrorTest.check(rejected, "unsafe workflow must be rejected");
        }
        System.out.println("PackagingTest: passed (POM, version, workflow, negative cases)");
    }
}
