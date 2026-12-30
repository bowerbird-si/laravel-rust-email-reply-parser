<?php

// Runs every case in ../cases through willdurand/email-reply-parser and writes ../fixtures/<group>.json with a
// provenance header.

declare(strict_types=1);

require __DIR__ . '/vendor/autoload.php';

$casesDir = dirname(__DIR__) . '/cases';
$outDir = dirname(__DIR__) . '/fixtures';
@mkdir($outDir, 0o755, true);

$installed = json_decode((string) file_get_contents(__DIR__ . '/vendor/composer/installed.json'), true);
$versions = [];
foreach ($installed['packages'] ?? $installed as $package) {
    $versions[$package['name']] = $package['version'];
}
ksort($versions);

foreach (glob($casesDir . '/*.json') ?: [] as $file) {
    $group = basename($file, '.json');
    $cases = json_decode((string) file_get_contents($file), true, flags: JSON_THROW_ON_ERROR);
    $out = [];
    foreach ($cases['cases'] as $case) {
        $out[] = $case + ["out" => dispatch($case)];
    }
    $fixture = [
        'generated_by' => [
            'generator' => 'conformance/php/generate.php',
            'php' => PHP_VERSION,
            'packages' => $versions,
        ],
        'group' => $group,
        'cases' => $out,
    ];
    file_put_contents("$outDir/$group.json", json_encode($fixture, JSON_PRETTY_PRINT | JSON_UNESCAPED_SLASHES | JSON_UNESCAPED_UNICODE) . "\n");
}

/** @param array<string, mixed> $case */
function dispatch(array $case): mixed
{
    $parser = new class extends EmailReplyParser\Parser\EmailParser {
        public bool $decorate = false;
        protected function createEmail(array $parts)
        {
            if ($this->decorate) {
                foreach ($parts as $part) {
                    $part->lines[] = '!';
                }
            }
            return parent::createEmail($parts);
        }
    };
    $parser->decorate = $case['builder'] ?? false;
    if (isset($case['header'])) $parser->setQuoteHeadersRegex(['~'.$case['header'].'~']);
    if (isset($case['signature'])) $parser->setSignatureRegex('~'.$case['signature'].'~');
    $body = hex2bin($case['body']);
    $mail = $parser->parse($body);
    return [
        'visible' => bin2hex($mail->getVisibleText()),
        'parts' => array_map(fn($p) => [bin2hex((string)$p), $p->isHidden(), $p->isSignature(),
            $p->isQuoted(), $p->isEmpty()], $mail->getFragments()),
    ];
}
