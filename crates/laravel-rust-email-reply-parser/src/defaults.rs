// Port of willdurand/email-reply-parser 2.10.0 (MIT). See NOTICE.

pub(super) const SIGNATURE: &str =
    r"/(?:^\s*--|^\s*__|^-\w|^-- $)|(?:^Sent from (my|Mail) (?:\s*\w+){1,4}$)|(?:^={30,}$)$/s";
pub(super) const NATIVE: &str =
    r"(?-u)(?s)(?:^\s*--|^\s*__|^-\w|^-- $)|(?:^Sent from (my|Mail) (?:\s*\w+){1,4}$)|(?:^={30,}$)$";
// PHP spelling, byte regex, and UTF mode. The first five use a bounded scanner.
pub(super) const HEADERS: &[(&str, &str, bool)] = &[
    (
        r"/^.{0,5}(On(?:(?!\bOn\b|\bwrote(\s|\xc2\xa0)?:).){0,1000}wrote(\s|\xc2\xa0)?:)$/ms",
        r"",
        false,
    ),
    (
        r"/^.{0,5}(Le\b(?:(?!\bLe\b|\bécrit(\s|\xc2\xa0)?:).){0,1000}écrit(\s|\xc2\xa0)?:)$/ms",
        r"",
        false,
    ),
    (
        r"/^.{0,5}(El(?:(?!\bEl\b|\bescribió\s?:).){0,1000}escribió\s?:)$/ms",
        r"",
        false,
    ),
    (
        r"/^.{0,5}(El(?:(?!\bEl\b|\bha escrit\s?:).){0,1000}ha escrit\s?:)$/ms",
        r"",
        false,
    ),
    (
        r"/^.{0,5}(Il(?:(?!\bIl\b|\bscritto(\s|\xc2\xa0)?:).){0,1000}scritto(\s|\xc2\xa0)?:)$/ms",
        r"",
        false,
    ),
    (
        r"/^[\S\s]+ (написа(л|ла|в)+)+:$/msu",
        r"(?ms)^.+ (написа(?:л|ла|в)+)+:$",
        true,
    ),
    (
        r"/^\s*(Op\s.+?(schreef|geschreven).+:)$/ms",
        r"(?-u)(?ms)^\s*(Op\s.+?(?:schreef|geschreven).+:)$",
        false,
    ),
    (
        r"/^\s*((W\sdniu|Dnia)\s.+?(pisze|napisał(\(a\))?):)$/msu",
        r"(?ms)^\s*((?:W\sdniu|Dnia)\s.+?(?:pisze|napisał(?:\(a\))?):)$",
        true,
    ),
    (
        r"/^\s*(Den\s.+\sskrev\s.+:)$/m",
        r"(?-u)(?m)^\s*(Den\s.+\sskrev\s.+:)$",
        false,
    ),
    (
        r"/^\s*(Am\s.+\sum\s.+\sschrieb\s.+:)$/m",
        r"(?-u)(?m)^\s*(Am\s.+\sum\s.+\sschrieb\s.+:)$",
        false,
    ),
    (
        r"/^(在.+写道：)$/ms",
        r"(?-u)(?ms)^(\xe5\x9c\xa8.+\xe5\x86\x99\xe9\x81\x93\xef\xbc\x9a)$",
        false,
    ),
    (
        r"/^(20[0-9]{2}\..+\s작성:)$/m",
        r"(?-u)(?m)^(20[0-9]{2}\..+\s\xec\x9e\x91\xec\x84\xb1:)$",
        false,
    ),
    (
        r"/^(20[0-9]{2}\/.+のメッセージ:)$/m",
        r"(?-u)(?m)^(20[0-9]{2}\/.+\xe3\x81\xae\xe3\x83\xa1\xe3\x83\x83\xe3\x82\xbb\xe3\x83\xbc\xe3\x82\xb8:)$",
        false,
    ),
    (
        r"/^(.+\s<.+>\sschrieb:)$/m",
        r"(?-u)(?m)^(.+\s<.+>\sschrieb:)$",
        false,
    ),
    (
        r"/^\s*(From\s?:.+\s?(\[|<).+(\]|>))/mu",
        r"(?m)^\s*(From\s?:.+\s?(\[|<).+(\]|>))",
        true,
    ),
    (
        r"/^\s*(发件人\s?:.+\s?(\[|<).+(\]|>))/mu",
        r"(?m)^\s*(发件人\s?:.+\s?(\[|<).+(\]|>))",
        true,
    ),
    (
        r"/^\s*(De\s?:.+\s?(\[|<).+(\]|>))/mu",
        r"(?m)^\s*(De\s?:.+\s?(\[|<).+(\]|>))",
        true,
    ),
    (
        r"/^\s*(Van\s?:.+\s?(\[|<).+(\]|>))/mu",
        r"(?m)^\s*(Van\s?:.+\s?(\[|<).+(\]|>))",
        true,
    ),
    (
        r"/^\s*(Da\s?:.+\s?(\[|<).+(\]|>))/mu",
        r"(?m)^\s*(Da\s?:.+\s?(\[|<).+(\]|>))",
        true,
    ),
    (
        r"/^(20[0-9]{2}\-(?:0?[1-9]|1[012])\-(?:0?[0-9]|[1-2][0-9]|3[01]|[1-9])\s[0-2]?[0-9]:\d{2}\s.+?:)$/ms",
        r"(?-u)(?ms)^(20[0-9]{2}\-(?:0?[1-9]|1[012])\-(?:0?[0-9]|[1-2][0-9]|3[01]|[1-9])\s[0-2]?[0-9]:\d{2}\s.+?:)$",
        false,
    ),
    (
        r"/^\s*([a-z]{3,4}\.\s.+\sskrev\s.+:)$/ms",
        r"(?-u)(?ms)^\s*([a-z]{3,4}\.\s.+\sskrev\s.+:)$",
        false,
    ),
];
