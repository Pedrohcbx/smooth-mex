//! What this Windows lets a normal program see of a paired iPhone. A trial, apart from Smooth: it changes nothing, and prints no
//! names, titles or texts. `iphone-teste.exe` looks at Bluetooth, `iphone-teste.exe avisos` at how Phone Link writes its
//! notifications.
use smooth_platform::sqlite::Db;
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};
use std::sync::Arc;
use std::time::Duration;
use windows::core::*;
use windows::Devices::Bluetooth::GenericAttributeProfile::*;
use windows::Devices::Bluetooth::*;
use windows::Devices::Enumeration::DeviceInformation;
use windows::Foundation::TypedEventHandler;
use windows::Storage::Streams::{DataReader, DataWriter};

const ANCS: GUID = GUID::from_u128(0x7905f431_b5ce_4e99_a40f_4b1e122d00d0);
const ANCS_SOURCE: GUID = GUID::from_u128(0x9fbf120d_6301_42d9_8c58_25e699a21dbd);
const AMS: GUID = GUID::from_u128(0x89d3502b_0f36_433a_8ef4_c502ad55f8dc);
const AMS_ENTITY: GUID = GUID::from_u128(0x2f7cabce_808d_411f_9a0c_bb92ba96c102);
const BATTERY: GUID = GUID::from_u128(0x0000180f_0000_1000_8000_00805f9b34fb);
const LEVEL: GUID = GUID::from_u128(0x00002a19_0000_1000_8000_00805f9b34fb);

fn name(g: &GUID) -> Option<&'static str> {
    [(ANCS, "ANCS (notificacoes)"), (AMS, "AMS (musica)"), (BATTERY, "bateria")].into_iter().find(|s| s.0 == *g).map(|s| s.1)
}
fn status(s: GattCommunicationStatus) -> &'static str {
    match s {
        GattCommunicationStatus::Success => "ok",
        GattCommunicationStatus::Unreachable => "o aparelho nao respondeu",
        GattCommunicationStatus::ProtocolError => "erro do aparelho",
        GattCommunicationStatus::AccessDenied => "o Windows nao deixou",
        _ => "?",
    }
}
/// The one characteristic of a service, as the device has it now.
fn one(s: &GattDeviceService, id: GUID) -> Result<GattCharacteristic> {
    let r = s.GetCharacteristicsForUuidWithCacheModeAsync(id, BluetoothCacheMode::Uncached)?.join()?;
    if r.Status()? != GattCommunicationStatus::Success {
        println!("    caracteristica: {}", status(r.Status()?));
    }
    r.Characteristics()?.GetAt(0)
}
/// Ask to be told, and count how often that happens.
fn listen(c: &GattCharacteristic, n: &Arc<AtomicU32>) -> Result<()> {
    let n = n.clone();
    c.ValueChanged(&TypedEventHandler::new(move |_, _| {
        n.fetch_add(1, Relaxed);
        Ok(())
    }))?;
    let r = c.WriteClientCharacteristicConfigurationDescriptorAsync(GattClientCharacteristicConfigurationDescriptorValue::Notify)?.join()?;
    println!("    inscricao: {}", status(r));
    Ok(())
}
fn look(d: &BluetoothLEDevice) -> Result<()> {
    let r = d.GetGattServicesWithCacheModeAsync(BluetoothCacheMode::Uncached)?.join()?;
    println!("  servicos: {}", status(r.Status()?));
    let (alerts, music) = (Arc::new(AtomicU32::new(0)), Arc::new(AtomicU32::new(0)));
    let mut kept = vec![];
    let mut others = 0;
    for s in r.Services()? {
        let id = s.Uuid()?;
        let Some(what) = name(&id) else {
            others += 1;
            continue;
        };
        println!("  {what}: existe");
        let done = || -> Result<()> {
            if id == BATTERY {
                let r = one(&s, LEVEL)?.ReadValueWithCacheModeAsync(BluetoothCacheMode::Uncached)?.join()?;
                println!("    leitura: {}", status(r.Status()?));
                if r.Status()? == GattCommunicationStatus::Success {
                    println!("    nivel: {}%", DataReader::FromBuffer(&r.Value()?)?.ReadByte()?);
                }
                return Ok(());
            }
            let c = one(&s, if id == ANCS { ANCS_SOURCE } else { AMS_ENTITY })?;
            listen(&c, if id == ANCS { &alerts } else { &music })?;
            if id == AMS {
                // Track, title: tell when it changes.
                let w = DataWriter::new()?;
                w.WriteBytes(&[2, 2])?;
                println!("    pedido: {}", status(c.WriteValueAsync(&w.DetachBuffer()?)?.join()?));
            }
            kept.push(c);
            Ok(())
        };
        let mut done = done;
        if let Err(e) = done() {
            println!("    falhou: {:#x}", e.code().0);
        }
    }
    println!("  outros servicos: {others}");
    if !kept.is_empty() {
        println!("  Esperando 60 segundos. Mande uma mensagem para o iPhone e troque a musica nele.");
        std::thread::sleep(Duration::from_secs(60));
        println!("  chegaram {} avisos de notificacao e {} de musica", alerts.load(Relaxed), music.load(Relaxed));
    }
    Ok(())
}
fn bluetooth() -> Result<()> {
    let all = DeviceInformation::FindAllAsyncAqsFilter(&BluetoothLEDevice::GetDeviceSelectorFromPairingState(true)?)?.join()?;
    println!("Aparelhos pareados por Bluetooth LE: {}", all.Size()?);
    for (i, d) in all.into_iter().enumerate() {
        let d = BluetoothLEDevice::FromIdAsync(&d.Id()?)?.join()?;
        let phone = d.Name()?.to_string().to_lowercase().contains("iphone");
        println!(
            "{}. {}, {}",
            i + 1,
            if phone { "tem iPhone no nome" } else { "outro aparelho" },
            if d.ConnectionStatus()? == BluetoothConnectionStatus::Connected { "conectado" } else { "desconectado" }
        );
        if let Err(e) = look(&d) {
            println!("  falhou: {:#x}", e.code().0);
        }
    }
    Ok(())
}

/// The tags and the names of their attributes, with the words left out.
fn bones(xml: &str) -> String {
    let (mut out, mut quote, mut tag, mut n) = (String::new(), None, false, 0);
    for c in xml.chars() {
        match (tag, quote, c) {
            (false, _, '<') => {
                if n > 0 {
                    out += &format!("[{n} letras]");
                }
                (tag, n) = (true, 0);
                out.push('<');
            }
            (false, ..) => n += !c.is_whitespace() as usize,
            (true, None, '>') => {
                tag = false;
                out.push('>');
            }
            (true, None, '"' | '\'') => {
                quote = Some(c);
                n = 0;
                out.push(c);
            }
            (true, Some(q), c) if c == q => {
                out += &format!("{n}");
                out.push(c);
                (quote, n) = (None, 0);
            }
            (true, Some(_), _) => n += 1,
            (true, None, c) => out.push(c),
        }
    }
    out
}
fn alerts() -> Option<()> {
    let dir = std::env::var_os("LOCALAPPDATA")?;
    let db = Db::open(&std::path::Path::new(&dir).join(r"Microsoft\Windows\Notifications\wpndatabase.db"))?;
    let all = db.rows(c"SELECT n.Payload, h.PrimaryId FROM Notification n JOIN NotificationHandler h ON h.RecordId = n.HandlerId WHERE n.Type = 'toast' AND h.PrimaryId LIKE '%YourPhone%' ORDER BY n.ArrivalTime DESC LIMIT ?1", 5)?;
    println!("Notificacoes do Vincular ao Celular na central: {}", all.len());
    for r in all {
        println!("{}\n{}\n", r.get(1)?, bones(r.first()?));
    }
    Some(())
}

fn main() {
    if std::env::args().nth(1).as_deref() == Some("avisos") {
        if alerts().is_none() {
            println!("Nao consegui ler a lista de notificacoes do Windows.");
        }
    } else if let Err(e) = bluetooth() {
        println!("O Bluetooth nao respondeu: {:#x}", e.code().0);
    }
    println!("Fim. Aperte Enter para fechar.");
    let _ = std::io::stdin().read_line(&mut String::new());
}

#[test]
fn no_words_are_left() {
    let b = bones(r#"<toast launch="chat=Ana > 1"><text>Ana: oi</text><image src='C:\ana.png'/></toast>"#);
    assert_eq!(b, "<toast launch=\"12\"><text>[6 letras]</text><image src='10'/></toast>");
}
