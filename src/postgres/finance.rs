// PostgreSQL local ledger. Money is integer cents; payment and allocation are one transaction.
use anyhow::{ensure,Result};
use postgres::Transaction;
use serde_json::{Value as V,json};
fn t(a:&V,k:&str)->String{a[k].as_str().unwrap_or_default().trim().to_owned()}
fn date(v:&str)->Result<String>{Ok(crate::day(v)?.to_owned())}
fn month(v:&str)->Result<String>{Ok(format!("{}-01",crate::month(v)?))}
fn unit(tx:&mut Transaction<'_>,tenant:&str,legacy:&str)->Result<String>{
    let rows=tx.query("SELECT id::text FROM rahat.units WHERE tenant_id=($1::text)::uuid AND (legacy_id=$2 OR id::text=$2) FOR UPDATE",&[&tenant,&legacy])?;
    ensure!(rows.len()==1,"Əmlak seçimi etibarsızdır");Ok(rows[0].get(0))
}
pub fn run(tx:&mut Transaction<'_>,tenant:&str,actor:&str,op:&str,a:&V)->Result<V>{
    let amount=a["amount"].as_i64().unwrap_or(0);
    let detail=match op{
        "service"=>{
            let title=t(a,"title");let start=month(&t(a,"start"))?;let finish=t(a,"finish");let finish=if finish.is_empty(){None}else{Some(month(&finish)?)};
            ensure!(!title.is_empty()&&title.chars().count()<=200&&(1..=1_000_000_000).contains(&amount)&&finish.as_ref().is_none_or(|d|d>=&start),"Tarif məlumatı düzgün deyil");
            let uid=unit(tx,tenant,&t(a,"unit"))?;
            ensure!(tx.execute("INSERT INTO rahat.services(tenant_id,unit_id,title,fee_cents,starts_on,ends_on) SELECT ($1::text)::uuid,($2::text)::uuid,$3,$4,($5::text)::date,($6::text)::date WHERE NOT EXISTS(SELECT 1 FROM rahat.services WHERE tenant_id=($1::text)::uuid AND unit_id=($2::text)::uuid AND title=$3 AND (ends_on IS NULL OR ends_on>=($5::text)::date) AND (($6::text)::date IS NULL OR starts_on<=($6::text)::date))",&[&tenant,&uid,&title,&amount,&start,&finish])?==1,"Tarif tarixləri üst-üstə düşür");
            uid
        }
        "end"=>{
            let finish=month(&t(a,"finish"))?;let id=t(a,"id");
            let uid:String=tx.query_one("SELECT unit_id::text FROM rahat.services WHERE tenant_id=($1::text)::uuid AND id::text=$2",&[&tenant,&id])?.get(0);
            let _=unit(tx,tenant,&uid)?;
            ensure!(tx.execute("UPDATE rahat.services SET ends_on=($3::text)::date WHERE tenant_id=($1::text)::uuid AND id::text=$2 AND starts_on<=($3::text)::date AND NOT EXISTS(SELECT 1 FROM rahat.bills WHERE tenant_id=($1::text)::uuid AND service_id::text=$2 AND period>($3::text)::date)",&[&tenant,&id,&finish])?==1,"Tarif bağlana bilmədi");
            id
        }
        "bill"=>{
            let period=month(&t(a,"period"))?;let issued=date(&t(a,"issued"))?;let due=date(&t(a,"due"))?;
            ensure!(issued<=due,"Faktura tarixi düzgün deyil");
            let n=tx.execute("INSERT INTO rahat.bills(tenant_id,service_id,period,issued_on,due_on,total_cents) SELECT tenant_id,id,($2::text)::date,($3::text)::date,($4::text)::date,fee_cents FROM rahat.services WHERE tenant_id=($1::text)::uuid AND starts_on<=($2::text)::date AND (ends_on IS NULL OR ends_on>=($2::text)::date) ON CONFLICT(tenant_id,service_id,period) DO NOTHING",&[&tenant,&period,&issued,&due])?;
            format!("{period} — {n} yeni faktura")
        }
        "pay"=>{
            let uid=unit(tx,tenant,&t(a,"unit"))?;let d=date(&t(a,"day"))?;let payer=t(a,"payer");let method=t(a,"method");let reference=t(a,"ref");let note=t(a,"note");let bill=t(a,"id");
            ensure!((1..=1_000_000_000).contains(&amount)&&!payer.is_empty()&&payer.chars().count()<=200&&!reference.is_empty()&&reference.chars().count()<=200&&note.chars().count()<=4000&&matches!(method.as_str(),"Nağd"|"Bank"|"Terminal"|"Digər"),"Ödəniş məlumatı düzgün deyil");
            let pid:String=tx.query_one("INSERT INTO rahat.payments(tenant_id,unit_id,actor_id,payer,amount_cents,paid_on,method,reference,note) VALUES(($1::text)::uuid,($2::text)::uuid,($3::text)::uuid,$4,$5,($6::text)::date,$7,$8,$9) RETURNING id::text",&[&tenant,&uid,&actor,&payer,&amount,&d,&method,&reference,&note])?.get(0);
            let rows=tx.query("SELECT b.id::text,b.total_cents-coalesce((SELECT sum(a.amount_cents)::bigint FROM rahat.allocations a JOIN rahat.payments p ON (p.tenant_id,p.id)=(a.tenant_id,a.payment_id) WHERE (a.tenant_id,a.bill_id)=(b.tenant_id,b.id) AND p.reversal_reason IS NULL),0) outstanding FROM rahat.bills b JOIN rahat.services s ON (s.tenant_id,s.id)=(b.tenant_id,b.service_id) WHERE b.tenant_id=($1::text)::uuid AND s.unit_id=($2::text)::uuid AND b.issued_on<=($3::text)::date AND ($4='' OR b.id::text=$4) ORDER BY b.due_on,b.id",&[&tenant,&uid,&d,&bill])?;
            let mut left=amount;
            for row in rows{
                let bid:String=row.get(0);let due:i64=row.get(1);if due<=0{continue;}let x=left.min(due);
                tx.execute("INSERT INTO rahat.allocations(tenant_id,payment_id,bill_id,amount_cents) VALUES(($1::text)::uuid,($2::text)::uuid,($3::text)::uuid,$4)",&[&tenant,&pid,&bid,&x])?;
                left-=x;if left==0{break;}
            }
            ensure!(left==0,"Məbləğ həmin tarixdə açıq borcdan çoxdur");
            format!("{pid} — {uid}")
        }
        "reverse"=>{
            let id=t(a,"id");let reason=t(a,"reason");ensure!(!reason.is_empty()&&reason.chars().count()<=1000,"Ləğv səbəbi tələb olunur");
            let uid:String=tx.query_one("SELECT unit_id::text FROM rahat.payments WHERE tenant_id=($1::text)::uuid AND id::text=$2",&[&tenant,&id])?.get(0);
            let _=unit(tx,tenant,&uid)?;
            ensure!(tx.execute("UPDATE rahat.payments SET reversal_reason=$3 WHERE tenant_id=($1::text)::uuid AND id::text=$2 AND reversal_reason IS NULL",&[&tenant,&id,&reason])?==1,"Ləğv alınmadı");
            id
        }
        _=>anyhow::bail!("Maliyyə əməliyyatı tanınmadı"),
    };
    Ok(json!(detail))
}
pub fn export(tx:&mut Transaction<'_>,tenant:&str,root:&std::path::Path,a:&V)->Result<V>{
    let from=date(&t(a,"from"))?;let to=date(&t(a,"to"))?;ensure!(from<=to,"Hesabat tarixləri düzgün deyil");let block=t(a,"block");
    let mut payments=vec![json!(["ID","Tarix","Əmlak ID","Blok","Ödəyici","Üsul","AZN","Operator","İstinad"])];
    let mut summary=std::collections::BTreeMap::<String,i64>::new();
    for r in tx.query("SELECT p.id::text,p.paid_on::text,coalesce(u.legacy_id,u.id::text),e.name,p.payer,p.method,p.amount_cents,coalesce(s.username,''),p.reference FROM rahat.payments p JOIN rahat.units u ON(p.tenant_id,p.unit_id)=(u.tenant_id,u.id) JOIN rahat.floors f ON(f.tenant_id,f.id)=(u.tenant_id,u.floor_id) JOIN rahat.entrances e ON(e.tenant_id,e.id)=(f.tenant_id,f.entrance_id) LEFT JOIN rahat.staff s ON(s.tenant_id,s.id)=(p.tenant_id,p.actor_id) WHERE p.tenant_id=($1::text)::uuid AND p.reversal_reason IS NULL AND p.paid_on BETWEEN ($2::text)::date AND ($3::text)::date AND ($4='' OR e.name=$4) ORDER BY p.paid_on,p.id",&[&tenant,&from,&to,&block])?{
        let method:String=r.get(5);let cents:i64=r.get(6);*summary.entry(method.clone()).or_default()+=cents;
        payments.push(json!([r.get::<_,String>(0),r.get::<_,String>(1),r.get::<_,String>(2),r.get::<_,String>(3),r.get::<_,String>(4),method,cents as f64/100.,r.get::<_,String>(7),r.get::<_,String>(8)]));
    }
    let header=json!(["№","Əmlak ID","Blok","Xidmət","Dövr","Verilib","Son tarix","AZN","Cari ödəniş","Cari borc"]);
    let mut bills=vec![header.clone()];let mut debt=vec![header];
    for r in tx.query("SELECT b.id::text,coalesce(u.legacy_id,u.id::text),e.name,s.title,to_char(b.period,'YYYY-MM'),b.issued_on::text,b.due_on::text,b.total_cents,coalesce((SELECT sum(a.amount_cents)::bigint FROM rahat.allocations a JOIN rahat.payments p ON(p.tenant_id,p.id)=(a.tenant_id,a.payment_id) WHERE(a.tenant_id,a.bill_id)=(b.tenant_id,b.id) AND p.reversal_reason IS NULL),0) FROM rahat.bills b JOIN rahat.services s ON(s.tenant_id,s.id)=(b.tenant_id,b.service_id) JOIN rahat.units u ON(u.tenant_id,u.id)=(s.tenant_id,s.unit_id) JOIN rahat.floors f ON(f.tenant_id,f.id)=(u.tenant_id,u.floor_id) JOIN rahat.entrances e ON(e.tenant_id,e.id)=(f.tenant_id,f.entrance_id) WHERE b.tenant_id=($1::text)::uuid AND ($2='' OR e.name=$2) ORDER BY b.issued_on,b.id",&[&tenant,&block])?{
        let issue:String=r.get(5);let total:i64=r.get(7);let paid:i64=r.get(8);let rest=total-paid;
        let row=json!([r.get::<_,String>(0),r.get::<_,String>(1),r.get::<_,String>(2),r.get::<_,String>(3),r.get::<_,String>(4),issue,r.get::<_,String>(6),total as f64/100.,paid as f64/100.,rest as f64/100.]);
        if rest>0{debt.push(row.clone())}
        if issue>=from&&issue<=to{bills.push(row)}
    }
    let mut sums=vec![json!(["Başlanğıc","Son","Blok","Üsul","AZN"])];
    for method in ["Nağd","Bank","Terminal","Digər"]{sums.push(json!([from,to,block,method,*summary.get(method).unwrap_or(&0) as f64/100.]));}
    let mut report=json!({"1 Mədaxil":payments,"2 Dövrün fakturaları":bills,"3 Cari açıq borc":debt,"4 Yekun":sums});
    crate::format_report_dates(&mut report);
    let path=root.join(format!("Hesabat-PG-{}.xlsx",chrono::Utc::now().timestamp_nanos_opt().unwrap_or_default()));
    crate::excel(&path,&report)?;Ok(json!(path))
}


// A complex tariff is first previewed and then written atomically to the
// existing per-property ledger. Money remains integer cents; area multiplication
// is performed as PostgreSQL numeric, not binary floating-point.
pub fn platform_tariff(tx:&mut Transaction<'_>,tenant:&str,a:&V,write:bool)->Result<V>{
    let complex=t(a,"complexId");let title=t(a,"title");let mode=t(a,"method");let scope=t(a,"kind");
    let amount=a["amount"].as_i64().unwrap_or(0);
    let start=month(&t(a,"start"))?;let end=t(a,"finish");
    let end=if end.is_empty(){None}else{Some(month(&end)?)};
    ensure!(!title.is_empty()&&title.chars().count()<=200&&!title.chars().any(char::is_control)&&(1..=1_000_000_000).contains(&amount)&&end.as_ref().is_none_or(|v|v>=&start),"Tarif məlumatı düzgün deyil");
    ensure!(matches!(mode.as_str(),"fixed"|"area")&&matches!(scope.as_str(),""|"apartment"|"office"|"shop"|"storage"|"parking"|"technical"|"other"),"Tarif məlumatı düzgün deyil");
    ensure!(tx.query_opt("SELECT id::text FROM rahat.complexes WHERE tenant_id=($1::text)::uuid AND id::text=$2",&[&tenant,&complex])?.is_some(),"Kompleks tapılmadı");
    let sql="SELECT u.id::text,CASE WHEN $3='fixed' THEN $4::bigint ELSE CASE WHEN u.area_m2 IS NULL THEN NULL ELSE round(u.area_m2*($4::bigint)::numeric)::bigint END END AS fee,EXISTS(SELECT 1 FROM rahat.services s WHERE (s.tenant_id,s.unit_id)=(u.tenant_id,u.id) AND s.title=$5 AND (s.ends_on IS NULL OR s.ends_on>=($6::text)::date) AND (($7::text)::date IS NULL OR s.starts_on<=($7::text)::date)) AS conflict FROM rahat.units u WHERE u.tenant_id=($1::text)::uuid AND u.complex_id::text=$2 AND ($8='' OR u.kind=$8) ORDER BY u.id";
    let args:[&(dyn postgres::types::ToSql+Sync);8]=[&tenant,&complex,&mode,&amount,&title,&start,&end,&scope];
    let rows=if write{tx.query(&format!("{sql} FOR UPDATE OF u"),&args)?}else{tx.query(sql,&args)?};
    ensure!(!rows.is_empty()&&rows.len()<=10_000,"Tarif üçün uyğun əmlak yoxdur");
    let mut total=0i64;let mut invalid=0usize;let mut conflicts=0usize;
    let mut prepared=Vec::new();
    for row in rows{
        let id:String=row.get(0);let fee:Option<i64>=row.get(1);let conflict:bool=row.get(2);
        if conflict{conflicts+=1}
        if let Some(fee)=fee.filter(|f|(1..=1_000_000_000).contains(f)){total=total.checked_add(fee).ok_or_else(||anyhow::anyhow!("Tarif məbləği düzgün deyil"))?;prepared.push((id,fee));}else{invalid+=1}
    }
    let count=prepared.len()+invalid;
    if write{
        ensure!(a["confirm"]==true&&a["expectedCount"].as_u64()==Some(count as u64)&&a["expectedTotal"].as_i64()==Some(total),"Tarif önizləməsini yeniləyin");
        ensure!(invalid==0&&conflicts==0,"Tarifdə uyğun olmayan və ya təkrarlanan əmlak var");
        for (unit,fee) in prepared{
            ensure!(tx.execute("INSERT INTO rahat.services(tenant_id,unit_id,title,fee_cents,starts_on,ends_on) VALUES(($1::text)::uuid,($2::text)::uuid,$3,$4,($5::text)::date,($6::text)::date)",&[&tenant,&unit,&title,&fee,&start,&end])?==1,"Tarif saxlanılmadı");
        }
    }
    Ok(json!({"count":count,"totalCents":total,"invalid":invalid,"conflicts":conflicts,"saved":write}))
}

pub fn platform_comparison(tx:&mut Transaction<'_>,tenant:&str,a:&V)->Result<V>{
    let first=t(a,"firstComplexId");let second=t(a,"secondComplexId");
    let from=date(&t(a,"from"))?;let to=date(&t(a,"to"))?;
    ensure!(!first.is_empty()&&!second.is_empty()&&first!=second&&from<=to,"Müqayisə seçimi düzgün deyil");
    let mut out=Vec::new();
    for id in [first,second]{
        let r=tx.query_opt("SELECT c.name, (SELECT count(*) FROM rahat.units u WHERE (u.tenant_id,u.complex_id)=(c.tenant_id,c.id)),(SELECT count(*) FROM rahat.access_devices d WHERE (d.tenant_id,d.complex_id)=(c.tenant_id,c.id)),coalesce((SELECT sum(p.amount_cents)::bigint FROM rahat.payments p JOIN rahat.units u ON(u.tenant_id,u.id)=(p.tenant_id,p.unit_id) WHERE (u.tenant_id,u.complex_id)=(c.tenant_id,c.id) AND p.reversal_reason IS NULL AND p.paid_on BETWEEN ($3::text)::date AND ($4::text)::date),0),coalesce((SELECT sum(b.total_cents)::bigint FROM rahat.bills b JOIN rahat.services s ON(s.tenant_id,s.id)=(b.tenant_id,b.service_id) JOIN rahat.units u ON(u.tenant_id,u.id)=(s.tenant_id,s.unit_id) WHERE (u.tenant_id,u.complex_id)=(c.tenant_id,c.id) AND b.issued_on BETWEEN ($3::text)::date AND ($4::text)::date),0),coalesce((SELECT sum(b.total_cents-coalesce((SELECT sum(a.amount_cents)::bigint FROM rahat.allocations a JOIN rahat.payments p ON(p.tenant_id,p.id)=(a.tenant_id,a.payment_id) WHERE (a.tenant_id,a.bill_id)=(b.tenant_id,b.id) AND p.reversal_reason IS NULL),0))::bigint FROM rahat.bills b JOIN rahat.services s ON(s.tenant_id,s.id)=(b.tenant_id,b.service_id) JOIN rahat.units u ON(u.tenant_id,u.id)=(s.tenant_id,s.unit_id) WHERE (u.tenant_id,u.complex_id)=(c.tenant_id,c.id)),0) FROM rahat.complexes c WHERE c.tenant_id=($1::text)::uuid AND c.id::text=$2",&[&tenant,&id,&from,&to])?.ok_or_else(||anyhow::anyhow!("Kompleks tapılmadı"))?;
        out.push(json!({"id":id,"name":r.get::<_,String>(0),"units":r.get::<_,i64>(1),"devices":r.get::<_,i64>(2),"paymentsCents":r.get::<_,i64>(3),"billedCents":r.get::<_,i64>(4),"currentDebtCents":r.get::<_,i64>(5)}))
    }
    Ok(json!({"from":from,"to":to,"complexes":out}))
}
